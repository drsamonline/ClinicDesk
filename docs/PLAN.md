# Plan — ClinicDesk Local Companion

**Repository:** https://github.com/drsamonline/ClinicDesk
**Written:** 2026-12-18

## Where it stands

A genuinely useful, genuinely offline clinic workstation guard: pre-flight service checks,
a SHA-256 delta backup vault and an SQLite desk register, with a Rust CLI and a Flask GUI.
The code quality is high for its size — argv-only process spawning, SQL-side aggregation,
formula-safe CSV. The gap is not craft, it is operational durability: the register has no
backup of itself, and the destructive path is the least tested.

## Now — this fortnight

1. **Protect the register.** Add `clinicdesk db backup` and `clinicdesk db restore`, writing
   a timestamped copy of `clinicdesk.db` into the existing vault directory, and call it
   automatically on app start (keep 30). Acceptance: a test that deletes the DB, restores from
   the vault, and reads back the same row count.
2. **Test the destructive paths.** Add Rust tests for retention pruning at `keep=0`, `keep=1`
   and `keep` greater than the number of archives, plus a restore over an existing directory.
   Acceptance: `cargo test` covers every branch in the vault module.
3. **Fix the first-run story.** Document the firewall prompt in the README with the exact dialog
   text, and add a `--no-browser` flag so a locked-down PC can start the server without Edge.

## Next — one to three months

4. **Multi-station sync without a server.** Export/import a signed delta of the register on a
   USB stick, using the same SHA-256 ledger already in the vault. Two desks, one register, no network.
5. **Print-ready day sheet.** The `@media print` stylesheet exists; add a tested A5 and A4 layout
   with the clinic letterhead slot, and a page-count guard so a 60-entry day does not spill one row.
6. **Role separation.** A read-only receptionist mode versus an admin mode for retention, restore
   and session control.

## Later — once the above is green

7. Ship signed releases with a published SHA-256 manifest (the release workflow already
   computes one — add signature verification to the README).
8. Consider merging the CLI and GUI into one binary so clinics have a single file to copy.

## What to reuse from your own fleet

- **`app-opd-register`** — a daily OPD register for multi-location clinics with month register,
  dashboard and Excel export. Directly overlaps this register. Either borrow its Excel export and
  dashboard layout, or decide that ClinicDesk is the workstation guard and `app-opd-register` is
  the register, and link them rather than both growing one.
- **`NIDHI`** — private record vault with records, folders, tags and links. If the register ever
  needs patient documents, link to this instead of adding attachments to SQLite.
- **`case-kit`** and **`app-encrypted-case-log`** — clinical case tracking and per-patient
  AES-256-GCM notes. The right place for clinical content; keep ClinicDesk to scheduling.
- **`crypto-kit`** — AES-256-GCM and PBKDF2 primitives, if you ever encrypt the register at rest.
- **`backup`** — a reusable snapshot workflow; use it to protect this repository before large merges.
- **`web-kit`** — shared offline-first runtime with storage, i18n (EN/HI/GU), CSV and PWA. The
  Flask GUI's `static/app.js` duplicates some of this; worth comparing before it grows.


## Non-goals

- No cloud sync, no accounts, no telemetry. This is the product's whole point.
- No patient clinical content in the register — that belongs in a case system.
- No Electron or Node runtime; the 4 GB / HDD constraint is real.

## Definition of done per milestone

Each milestone ships when: the repo's own doc guard passes, `pytest gui/tests` is green,
`cargo test` is green on Windows, and the release workflow produces a zip plus `SHA256SUMS.txt`
that a second machine can verify.
