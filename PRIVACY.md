# Privacy Policy (`ClinicDesk Local Companion`)

ClinicDesk Local Companion runs strictly offline on the local Windows workstation (`127.0.0.1`).

## Data Handling
- **Zero outbound telemetry or cloud sync:** Neither `clinicdesk.exe` nor `ClinicDesk_GUI.exe` opens outbound network connections or shares desk register entries, backup paths, or service checks.
- **Local storage only:** Workstation configuration and Desk Register slots are stored in a local SQLite database (`%LOCALAPPDATA%\ClinicDesk\clinicdesk.db`), and compressed vault snapshots are saved exclusively in the backup destination folder configured by the user.

## Retention & Erasure
- Rotating `.zip` vault snapshots automatically trim older copies according to the user's configured `keep` threshold (`7` default).
- Deleting `%LOCALAPPDATA%\ClinicDesk\` permanently removes local settings and the SQLite register.
