
<!-- visual:start -->
<p align="center">
  <img src="assets/readme/card.svg" alt="ClinicDesk: Universal Offline Workstation Pre-Flight Guard, SHA-256 Delta Backup Vault &amp; SQLite Desk Register 100% localhost-only Windows utility combining a zero-dependency Rust CLI (clinicdesk.exe) and zero-console Win10 Colourful Box Flask + SQLite GUI (ClinicDesk_GUI.exe)." width="100%">
</p>
<!-- visual:end -->
<div align="center">

<h1>ClinicDesk Local Companion</h1>

<p><strong>Universal Offline Workstation Pre-Flight Guard, SHA-256 Delta Backup Vault &amp; SQLite Desk Register</strong><br />
100% localhost-only Windows utility combining a zero-dependency Rust CLI (<code>clinicdesk.exe</code>) and zero-console Win10 Colourful Box Flask + SQLite GUI (<code>ClinicDesk_GUI.exe</code>).</p>

<p>
  <img src="https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011-0078D7?style=for-the-badge&logo=windows&logoColor=white" alt="Windows 10/11" />
  <img src="https://img.shields.io/badge/Rust-CLI%20(0%20Crates)-CE422B?style=for-the-badge&logo=rust&logoColor=white" alt="Rust Zero Dependencies" />
  <img src="https://img.shields.io/badge/Python-Flask%20%2B%20SQLite-107C10?style=for-the-badge&logo=flask&logoColor=white" alt="Flask SQLite" />
  <img src="https://img.shields.io/badge/Network-100%25%20Offline-744DA9?style=for-the-badge" alt="100% Offline" />
  <img src="https://img.shields.io/badge/License-MIT-CA5010?style=for-the-badge" alt="MIT License" />
</p>

</div>

---

## Core Capabilities

- **Universal Pre-Flight Guard (`clinicdesk preflight`):** Dynamically probes Windows OS essentials (`mpssvc`, `WlanSvc`, `Audiosrv`, `Spooler`, `EventLog`), optional workstation services, and configured executable paths without failing on PCs where optional apps aren't installed.
- **FIPS SHA-256 Delta Backup Vault (`vault backup` / `list` / `restore`):** Hashes source directories deterministically (`vault_manifest.json`), skips redundant duplicate `.zip` archives when contents are unchanged (`--force` overrides), enforces configurable rotating `keep` retention (`7` default), and restores cleanly.
- **Offline SQLite Desk Register:** Records appointments/slots per `centre` namespace directly in local SQLite (`%LOCALAPPDATA%\ClinicDesk\clinicdesk.db`), derives totals and department splits cleanly via SQL, prints with a dedicated `@media print` paper stylesheet, and neutralizes CSV formula injection on export.
- **Session Focus & App Launcher (`session`, `launch`):** Integrates optionally with WinForge Focus Mode (`winforge focus on`) or runs standalone, plus launches configured reader/practice executables directly without `cmd /c`.

---

## CLI Quick Reference

```powershell
clinicdesk preflight --json
clinicdesk vault backup --src C:\PracticeData --dest D:\Backups --keep 7 --json
clinicdesk vault list --dest D:\Backups --json
clinicdesk vault restore --snapshot D:\Backups\Vault_123456.zip --dest C:\Restore
clinicdesk session start --json
clinicdesk doctor --json
```

---

## Policies & Docs
- [Exhaustive Feature Spec](docs/ENHANCEMENT_PLAN.md)
- [Operational Disclaimer](DISCLAIMER.md)
- [Privacy Policy](PRIVACY.md)
- [Security Policy](SECURITY.md)
- [Contributing Guide](CONTRIBUTING.md)
- [Changelog](CHANGELOG.md)
- [MIT License](LICENSE)