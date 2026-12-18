from __future__ import annotations

import csv
import io
import json
import os
import sqlite3
import subprocess
import sys
from collections.abc import Iterator
from contextlib import contextmanager
from datetime import date
from pathlib import Path
from typing import Any

_CREATE_NO_WINDOW = 0x08000000 if sys.platform == "win32" else 0


def default_db_path() -> Path:
    local_app = os.environ.get("LOCALAPPDATA") or str(Path.home() / "AppData" / "Local")
    return Path(local_app) / "ClinicDesk" / "clinicdesk.db"


def resolve_clinicdesk_binary(explicit: str | None = None) -> str:
    if explicit:
        return explicit
    here = Path(__file__).resolve().parent
    candidates = [
        here / "clinicdesk.exe",
        here.parent / "cli" / "clinicdesk.exe",
        here.parent / "cli" / "target" / "x86_64-pc-windows-gnullvm" / "release" / "clinicdesk.exe",
        Path.home() / ".local" / "bin" / "clinicdesk.exe",
    ]
    for path in candidates:
        if path.is_file():
            return str(path)
    return "clinicdesk.exe"


def is_safe_arg(value: str) -> bool:
    cleaned = value.strip()
    return bool(cleaned) and "\0" not in cleaned and "\n" not in cleaned and "\r" not in cleaned


def csv_safe_cell(raw: Any) -> str:
    text = "" if raw is None else str(raw)
    if text.startswith(("=", "+", "-", "@", "\t", "\r")):
        return f"'{text}"
    return text


class ClinicDeskRunner:
    def __init__(self, exe_path: str | None = None) -> None:
        self.exe_path = resolve_clinicdesk_binary(exe_path)

    def _run_raw(self, args: list[str]) -> tuple[int, str, str]:
        try:
            proc = subprocess.run(
                [self.exe_path, *args],
                capture_output=True,
                text=True,
                timeout=60,
                check=False,
                creationflags=_CREATE_NO_WINDOW,
            )
            return proc.returncode, proc.stdout, proc.stderr
        except OSError as exc:
            return 1, "", f"Failed launching {self.exe_path}: {exc}"
        except subprocess.TimeoutExpired:
            return 1, "", "Command timed out after 60s"

    def run_json(self, args: list[str]) -> tuple[int, Any]:
        code, stdout, stderr = self._run_raw([*args, "--json"])
        if not stdout.strip():
            return code, {"error": stderr.strip() or "Empty CLI JSON output"}
        try:
            return code, json.loads(stdout)
        except json.JSONDecodeError as exc:
            return 1, {"error": f"Invalid JSON from CLI: {exc}"}

    def run_text(self, args: list[str]) -> tuple[int, str]:
        code, stdout, stderr = self._run_raw(args)
        combined = "\n".join(p for p in (stdout.strip(), stderr.strip()) if p)
        return code, combined or ("OK" if code == 0 else f"Exit {code}")


class LocalDeskStore:
    def __init__(self, db_path: Path | None = None) -> None:
        self.db_path = db_path or default_db_path()
        self.db_path.parent.mkdir(parents=True, exist_ok=True)
        self._init_schema()

    @contextmanager
    def _tx(self) -> Iterator[sqlite3.Connection]:
        conn = sqlite3.connect(str(self.db_path), timeout=10)
        conn.row_factory = sqlite3.Row
        try:
            with conn:
                yield conn
        finally:
            conn.close()

    def _init_schema(self) -> None:
        with self._tx() as conn:
            conn.execute(
                """
                CREATE TABLE IF NOT EXISTS settings (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                )
                """
            )
            conn.execute(
                """
                CREATE TABLE IF NOT EXISTS register_entries (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    entry_date TEXT NOT NULL,
                    centre TEXT NOT NULL DEFAULT 'Main',
                    patient_ref TEXT NOT NULL,
                    department TEXT NOT NULL DEFAULT 'General',
                    notes TEXT NOT NULL DEFAULT '',
                    status TEXT NOT NULL DEFAULT 'Waiting',
                    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
                )
                """
            )

    def get_config(self) -> dict[str, Any]:
        defaults: dict[str, Any] = {
            "sources": [str(Path.home() / "Documents")],
            "dest": str(Path.home() / "ClinicDesk_Backups"),
            "keep": 7,
            "services": "",
            "quick_app": "",
        }
        with self._tx() as conn:
            for row in conn.execute("SELECT key, value FROM settings").fetchall():
                try:
                    defaults[row["key"]] = json.loads(row["value"])
                except json.JSONDecodeError:
                    defaults[row["key"]] = row["value"]
        return defaults

    def save_config(self, cfg: dict[str, Any]) -> dict[str, Any]:
        current = self.get_config()
        for k in ("sources", "dest", "keep", "services", "quick_app"):
            if k in cfg:
                current[k] = cfg[k]
        with self._tx() as conn:
            for k, v in current.items():
                conn.execute(
                    "INSERT INTO settings(key, value) VALUES (?, ?) "
                    "ON CONFLICT(key) DO UPDATE SET value=excluded.value",
                    (k, json.dumps(v)),
                )
        return current

    def add_register_entry(self, payload: dict[str, Any]) -> int:
        entry_date = str(payload.get("entry_date") or date.today().isoformat()).strip()
        centre = str(payload.get("centre") or "Main").strip() or "Main"
        patient_ref = str(payload.get("patient_ref") or "").strip()
        department = str(payload.get("department") or "General").strip() or "General"
        notes = str(payload.get("notes") or "").strip()
        status = str(payload.get("status") or "Waiting").strip() or "Waiting"
        with self._tx() as conn:
            cur = conn.execute(
                """
                INSERT INTO register_entries (entry_date, centre, patient_ref, department, notes, status)
                VALUES (?, ?, ?, ?, ?, ?)
                """,
                (entry_date, centre, patient_ref, department, notes, status),
            )
            return int(cur.lastrowid or 0)

    def list_register(self, centre: str = "Main", month_prefix: str = "") -> dict[str, Any]:
        clauses = ["centre = ?"]
        params: list[Any] = [centre]
        if month_prefix:
            clauses.append("entry_date LIKE ?")
            params.append(f"{month_prefix}%")
        where = " AND ".join(clauses)
        with self._tx() as conn:
            rows = conn.execute(
                f"SELECT id, entry_date, centre, patient_ref, department, notes, status "
                f"FROM register_entries WHERE {where} ORDER BY entry_date DESC, id DESC",
                params,
            ).fetchall()
            dept_rows = conn.execute(
                f"SELECT department, COUNT(*) AS cnt FROM register_entries WHERE {where} GROUP BY department",
                params,
            ).fetchall()
        entries = [dict(r) for r in rows]
        depts = {str(r["department"]): int(r["cnt"]) for r in dept_rows}
        return {
            "entries": entries,
            "stats": {"total": len(entries), "departments": depts},
        }

    def delete_register_entry(self, entry_id: int) -> None:
        with self._tx() as conn:
            conn.execute("DELETE FROM register_entries WHERE id = ?", (entry_id,))

    def export_register_csv(self, centre: str = "Main", month_prefix: str = "") -> str:
        data = self.list_register(centre=centre, month_prefix=month_prefix)
        buf = io.StringIO()
        writer = csv.writer(buf)
        writer.writerow(["ID", "Date", "Centre", "Reference", "Department", "Status", "Notes"])
        for row in data["entries"]:
            writer.writerow([
                row["id"],
                csv_safe_cell(row["entry_date"]),
                csv_safe_cell(row["centre"]),
                csv_safe_cell(row["patient_ref"]),
                csv_safe_cell(row["department"]),
                csv_safe_cell(row["status"]),
                csv_safe_cell(row["notes"]),
            ])
        return buf.getvalue()


def pick_folder_dialog() -> str | None:
    py = sys.executable.replace("pythonw.exe", "python.exe")
    snippet = (
        "import tkinter as tk, tkinter.filedialog as fd; "
        "r = tk.Tk(); r.withdraw(); r.attributes('-topmost', True); "
        "print(fd.askdirectory(title='Select Folder') or '')"
    )
    try:
        proc = subprocess.run(
            [py, "-c", snippet],
            capture_output=True,
            text=True,
            timeout=120,
            check=False,
            creationflags=_CREATE_NO_WINDOW,
        )
        return proc.stdout.strip() or None
    except (OSError, subprocess.TimeoutExpired):
        return None
