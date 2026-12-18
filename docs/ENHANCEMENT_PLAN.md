# ClinicDesk Local Companion — Exhaustive Feature & Enhancement Spec (`v1.0.0`)

**Target Suite:** `ClinicDesk_Local_Companion/` & Clean GitHub Repo `ClinicDesk-GitHub/`  
**Design Principles:** 100% offline localhost (`127.0.0.1`), zero external telemetry or cloud dependencies, zero-crate pure `std` Rust CLI (`clinicdesk.exe`), zero-console Win10 launcher (`ClinicDesk_GUI.exe`), SQLite-backed offline register, delta-verified rotating backups, configurable across any Windows 10/11 workstation.

---

## 1. Pure-`std` Rust Engine (`cli/`)
1. **Universal Pre-Flight Service & Tool Guard (`preflight`):**
   - Queries universal OS essentials (`mpssvc`, `WlanSvc`, `Audiosrv`, `Spooler`, `EventLog`) plus user-configured services and installed optional services (`Everything`, `ClickToRunSvc`, etc.), verifying configured workspace paths and backup destination writability.
2. **SHA-256 Delta Backup Vault (`vault backup` / `vault list` / `vault restore`):**
   - Walks configured source folders safely, computes a combined FIPS 180-4 SHA-256 tree digest (`vault_manifest.json`), skips redundant snapshots when contents are unchanged (`--force` overrides), creates compressed timestamped `.zip` archives, enforces configurable `keep` retention (`7` default), and restores snapshots safely without ZipSlip path traversal.
3. **Focus Session Coordinator & App Launcher (`session <start|stop|status>`, `launch <exe>`):**
   - Cooperates optionally with sibling `WinForge` CLI (`winforge focus on/off`) when installed cleanly, and validates configured local tool paths before spawning (`CREATE_NO_WINDOW` / clean argv, zero `cmd /c`).
4. **System Doctor (`doctor [--json]`):**
   - Checks PowerShell archive support, optional `winforge.exe`, `sc.exe`, and backup root readiness.

---

## 2. Flask + SQLite Backend (`gui/`)
1. **Persistent Workstation Settings (`/api/config`, `/api/browse`):** Stores user backup sources, backup destination, custom service watchlist, retention count, and quick-launch tool paths in local SQLite (`settings` table).
2. **Offline Desk Register (`/api/register`, `/api/register/export.csv`):** Daily/monthly slot register scoped by `centre` namespace (`Main` / custom branch), deriving daily totals and department splits directly via SQL aggregation, with CSV formula-injection neutralization on Excel export.
3. **Vault & Pre-Flight Endpoints (`/api/preflight`, `/api/doctor`, `/api/vault/backup`, `/api/vault/list`, `/api/vault/restore`, `/api/session`, `/api/launch`):** Sets `Cache-Control: no-store` on `/api/*` and sanitizes all paths/tokens strictly.

---

## 3. Win10 Colourful Box UI, Print Stylesheet & Legal Hygiene
1. **Dual-Tab UI (`Operations & Vault` + `Offline Desk Register`):** Win10 jewel-tone cards, interactive snapshot list + safe restore modal, editable inline slot table with derived counts, and dedicated `@media print` stylesheet for paper file copies.
2. **WCAG Accessibility:** `100dvh`, `tabular-nums`, `prefers-reduced-motion`, modal focus restoration, `aria-selected`, `Escape` / `/` shortcuts, zero native alerts.
3. **Clean GitHub Repo (`ClinicDesk-GitHub/`):** `ci.yml`, `release.yml`, `check_docs.py`, `build_release.ps1`, `LICENSE`, `PRIVACY.md`, `SECURITY.md`, `DISCLAIMER.md`, `CONTRIBUTING.md`, `CHANGELOG.md`, and badges `README.md`.
