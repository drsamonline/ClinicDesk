import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from app import create_app


class FakeDeskRunner:
    def __init__(self):
        self.calls = []

    def run_json(self, args):
        self.calls.append(list(args))
        if args[0] == "preflight":
            return 0, {
                "services": [
                    {"name": "mpssvc", "running": True},
                    {"name": "Audiosrv", "running": True},
                ],
                "paths": [],
                "ready": True,
            }
        if args[0] == "doctor":
            return 0, {"version": "1.0.0", "powershell": True, "winforge_available": False, "sqlite_ok": True}
        if args[0] == "vault" and args[1] == "list":
            return 0, [{"name": "Vault_20261214.zip", "path": r"D:\Bk\Vault_20261214.zip", "size_bytes": 4096, "sha256": "abc123"}]
        if args[0] == "vault" and args[1] == "backup":
            return 0, {"created": True, "skipped_unchanged": False, "snapshot": r"D:\Bk\Vault_new.zip", "files": 12}
        if args[0] == "session":
            return 0, {"mode": args[1], "winforge_linked": False, "message": "OK"}
        return 0, {}

    def run_text(self, args):
        self.calls.append(list(args))
        return 0, "OK"


def test_clinicdesk_gui_preflight_vault_register_and_csv_formula_guard():
    runner = FakeDeskRunner()
    with tempfile.TemporaryDirectory() as tmp:
        db_path = Path(tmp) / "test_clinic.db"
        app = create_app(runner=runner, db_path=db_path)
        client = app.test_client()

        assert b"ClinicDesk" in client.get("/").data

        pf = client.get("/api/preflight")
        assert pf.status_code == 200
        assert pf.headers.get("Cache-Control") == "no-store"
        assert pf.get_json()["data"]["ready"] is True

        cfg_save = client.post("/api/config", json={"keep": 10, "services": "mpssvc,Audiosrv"})
        assert cfg_save.status_code == 200
        assert cfg_save.get_json()["config"]["keep"] == 10

        post_reg = client.post(
            "/api/register",
            json={
                "entry_date": "2026-12-14",
                "centre": "Main",
                "patient_ref": "P-101",
                "department": "General",
                "notes": "=CMD|'/C calc'!A0",
                "status": "Seen",
            },
        )
        assert post_reg.status_code == 201
        row_id = post_reg.get_json()["id"]

        get_reg = client.get("/api/register?centre=Main").get_json()
        assert get_reg["stats"]["total"] == 1
        assert get_reg["stats"]["departments"]["General"] == 1

        csv_res = client.get("/api/register/export.csv?centre=Main")
        assert csv_res.status_code == 200
        assert b"'=CMD" in csv_res.data

        assert client.delete(f"/api/register/{row_id}").status_code == 200
        assert client.get("/api/register?centre=Main").get_json()["stats"]["total"] == 0

        assert client.post("/api/session", json={"mode": "start"}).status_code == 200
        assert client.post("/api/session", json={"mode": "invalid"}).status_code == 400

        bad_bk = client.post("/api/vault/backup", json={"sources": [], "dest": ""})
        assert bad_bk.status_code == 400
        ok_bk = client.post("/api/vault/backup", json={"sources": [r"C:\Data"], "dest": r"D:\Bk", "keep": 5})
        assert ok_bk.status_code == 200
        assert ok_bk.get_json()["result"]["created"] is True
