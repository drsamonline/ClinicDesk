# Audit — ClinicDesk Local Companion

**Repository:** https://github.com/drsamonline/ClinicDesk
**Audit date:** 2026-12-18
**Version audited:** 1.0.0
**Auditor:** static analysis + test execution where the toolchain allowed

## How this audit was run

| Check | Tool | Result |
| --- | --- | --- |
| Repository cloned from GitHub and compared with the delivered archive | `git clone` | matches |
| All JSON config and data files parsed | `python json.load` | all files parsed, 0 invalid |
| Python byte-compiled | `python -m py_compile` | no syntax errors |
| Python linted | `ruff check` (default rules) | clean after autofix |
| Python test suite | `pytest gui/tests` | 1 passed |
| Workflow YAML parsed | `yaml.safe_load` | all workflows valid |
| Repository's own doc guard | `docs/check_docs.py` | passes |
| Rust compiled / tested | `cargo test` | **not run** |
| .NET compiled / tested | `dotnet build` / `dotnet test` | **not run** |

### What could not be verified here, and why

The audit ran on Linux with no Rust toolchain, no .NET SDK and no C compiler, and the
sandbox cannot reach `static.rust-lang.org` or `dot.net`. So:

- **No `cargo build`, `cargo test`, `cargo clippy` or `dotnet build` was executed.** Any statement
  below about Rust or C# behaviour comes from reading the code, not from running it.
- **No Windows behaviour was observed.** WPF windows, `winpeshl.ini`, registry writes, WMI
  queries and `winget`/`officec2rclient` interactions are all outside what this environment can run.
- The first GitHub Actions run on `windows-latest` is the real proof for anything compiled.

Where a claim rests on reading code rather than running it, the finding says so.

## Verified findings

- `python -m pytest gui/tests` — **1 passed**. The suite covers the SQLite register, CSV
  formula-injection neutralisation and the vault round-trip.
- `python docs/check_docs.py` — 15 required files present, every Markdown link resolves.
- `ruff check` — 22 findings, all mechanical (import order, `collections.abc` import,
  one unused import). Autofixed; suite re-run afterwards and still green.
- `scripts/build_release.ps1` carried two developer-machine paths
  (`G:\Users\Admin\.rustup\...` and `C:\Tools\llvm-mingw\...`). On any other machine,
  including `windows-latest`, the `if (Test-Path $LlvmClang)` guard meant the script silently
  skipped the gnullvm branch — it degraded rather than failed, but the hardcoded PATH edit was
  dead code. Replaced with `Get-Command` detection plus an `$env:LLVM_MINGW_BIN` override.
- Flask routes were checked for injection classes: no `shell=True`, no string-formatted SQL,
  no `eval`/`pickle`. The runner passes argv arrays to `subprocess.run` with an explicit timeout.

## Observations from reading the code

- The Rust CLI advertises **zero external crates** and **3 test functions** under `cli/`.
  For a tool that hashes directories, prunes retention and restores archives, three tests is thin:
  the destructive paths (`vault restore`, retention pruning) are the least covered.
- CSV injection is neutralised on export, which is the correct end. The import side is not
  guarded — acceptable, since the register only imports its own backup JSON, but worth a note
  in `SECURITY.md`.
- `clinicdesk_store.py` derives totals in SQL rather than in Python, which is the right call and
  keeps the print view and the API consistent.

## Risks worth tracking

1. **Restore is the highest-consequence operation and has the least test coverage.** A bad
   retention setting (`keep`) combined with a restore is the failure mode that loses a clinic's
   register.
2. **Single-file SQLite with no WAL or backup schedule.** `%LOCALAPPDATA%\ClinicDesk\clinicdesk.db`
   has no automatic copy. One disk fault loses the register; the vault protects source folders,
   not the database itself.
3. **The GUI binary is a Flask app packaged as an `.exe`.** First-run firewall prompts on
   locked-down clinic PCs are a realistic support burden even when binding to `127.0.0.1`.

## Changed in this pass

- Import order and `collections.abc` import modernised across `gui/` (ruff autofix).
- `scripts/build_release.ps1`: hardcoded toolchain paths replaced with portable detection.
- Added `docs/AUDIT.md` and `docs/PLAN.md`.

## Not verified — test these on Windows

1. `cargo test` and `cargo clippy --all-targets -- -D warnings` on Windows.
2. `python -m pytest gui/tests -v` on Windows, where the GUI binary path resolves.
3. `scripts/build_release.ps1 -OutDir dist` end to end, on a machine that is not the author's.
4. The print stylesheet at real paper size, and the export CSV opened in Excel.

