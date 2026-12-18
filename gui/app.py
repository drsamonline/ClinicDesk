from __future__ import annotations

from pathlib import Path
from typing import Any

from flask import Flask, Response, jsonify, render_template, request

from clinicdesk_store import (
    ClinicDeskRunner,
    LocalDeskStore,
    is_safe_arg,
    pick_folder_dialog,
)


def create_app(
    runner: Any | None = None,
    db_path: Path | None = None,
    exe_path: str | None = None,
) -> Flask:
    app = Flask(__name__, template_folder="templates", static_folder="static")
    svc = runner or ClinicDeskRunner(exe_path)
    store = LocalDeskStore(db_path)

    @app.after_request
    def _no_cache(resp: Response) -> Response:
        if request.path.startswith("/api/"):
            resp.headers["Cache-Control"] = "no-store"
        return resp

    @app.get("/")
    def index():
        return render_template("index.html")

    @app.get("/api/config")
    def api_get_config():
        return jsonify({"config": store.get_config()})

    @app.post("/api/config")
    def api_save_config():
        payload = request.get_json(silent=True) or {}
        saved = store.save_config(payload)
        return jsonify({"config": saved})

    @app.post("/api/browse")
    def api_browse():
        return jsonify({"path": pick_folder_dialog() or ""})

    @app.get("/api/preflight")
    def api_preflight():
        cfg = store.get_config()
        args = ["preflight"]
        services = str(cfg.get("services") or "").strip()
        quick_app = str(cfg.get("quick_app") or "").strip()
        if services and is_safe_arg(services):
            args.extend(["--services", services])
        if quick_app and is_safe_arg(quick_app):
            args.extend(["--apps", quick_app])
        code, data = svc.run_json(args)
        return jsonify({"exit_code": code, "data": data}), (200 if code == 0 else 400)

    @app.get("/api/doctor")
    def api_doctor():
        code, data = svc.run_json(["doctor"])
        return jsonify({"exit_code": code, "data": data})

    @app.post("/api/vault/backup")
    def api_vault_backup():
        payload = request.get_json(silent=True) or {}
        cfg = store.get_config()
        sources = payload.get("sources") if "sources" in payload else cfg.get("sources", [])
        dest = str(payload.get("dest") if "dest" in payload else cfg.get("dest", "")).strip()
        try:
            keep = int(payload.get("keep") or cfg.get("keep") or 7)
        except (TypeError, ValueError):
            keep = 7
        force = bool(payload.get("force", False))
        clean_srcs = [str(s).strip() for s in (sources or []) if is_safe_arg(str(s))]
        if not clean_srcs or not is_safe_arg(dest):
            return jsonify({"error": "Configure valid backup source folder(s) and destination first."}), 400
        args = ["vault", "backup", "--src", ",".join(clean_srcs), "--dest", dest, "--keep", str(max(1, keep))]
        if force:
            args.append("--force")
        code, result = svc.run_json(args)
        return jsonify({"exit_code": code, "result": result}), (200 if code == 0 else 400)

    @app.get("/api/vault/list")
    def api_vault_list():
        dest = str(request.args.get("dest") or store.get_config().get("dest") or "").strip()
        if not is_safe_arg(dest):
            return jsonify({"snapshots": []})
        code, items = svc.run_json(["vault", "list", "--dest", dest])
        snap_list = items if isinstance(items, list) else []
        return jsonify({"exit_code": code, "snapshots": snap_list})

    @app.post("/api/vault/restore")
    def api_vault_restore():
        payload = request.get_json(silent=True) or {}
        snapshot = str(payload.get("snapshot", "")).strip()
        dest = str(payload.get("dest", "")).strip()
        if not is_safe_arg(snapshot) or not is_safe_arg(dest):
            return jsonify({"error": "Valid snapshot path and restore destination required."}), 400
        code, output = svc.run_text(["vault", "restore", "--snapshot", snapshot, "--dest", dest])
        return jsonify({"exit_code": code, "output": output}), (200 if code == 0 else 400)

    @app.post("/api/session")
    def api_session():
        payload = request.get_json(silent=True) or {}
        mode = str(payload.get("mode", "status")).strip().lower()
        if mode not in {"start", "stop", "status"}:
            return jsonify({"error": "mode must be 'start', 'stop', or 'status'"}), 400
        code, data = svc.run_json(["session", mode])
        return jsonify({"exit_code": code, "session": data}), (200 if code == 0 else 400)

    @app.post("/api/launch")
    def api_launch():
        payload = request.get_json(silent=True) or {}
        exe = str(payload.get("exe_path") or store.get_config().get("quick_app") or "").strip()
        if not is_safe_arg(exe):
            return jsonify({"error": "Configure an application executable path first."}), 400
        code, output = svc.run_text(["launch", exe])
        return jsonify({"exit_code": code, "output": output}), (200 if code == 0 else 400)

    @app.get("/api/register")
    def api_get_register():
        centre = str(request.args.get("centre") or "Main").strip() or "Main"
        month = str(request.args.get("month") or "").strip()
        return jsonify(store.list_register(centre=centre, month_prefix=month))

    @app.post("/api/register")
    def api_add_register():
        payload = request.get_json(silent=True) or {}
        if not str(payload.get("patient_ref", "")).strip():
            return jsonify({"error": "Reference / Name is required."}), 400
        row_id = store.add_register_entry(payload)
        return jsonify({"id": row_id}), 201

    @app.delete("/api/register/<int:entry_id>")
    def api_del_register(entry_id: int):
        store.delete_register_entry(entry_id)
        return jsonify({"deleted": entry_id})

    @app.get("/api/register/export.csv")
    def api_export_csv():
        centre = str(request.args.get("centre") or "Main").strip() or "Main"
        month = str(request.args.get("month") or "").strip()
        csv_body = store.export_register_csv(centre=centre, month_prefix=month)
        return Response(
            csv_body,
            mimetype="text/csv; charset=utf-8",
            headers={"Content-Disposition": f"attachment; filename=ClinicDesk_Register_{centre}.csv"},
        )

    return app
