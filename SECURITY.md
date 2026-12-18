# Security Policy

1. **Localhost Binding Only:** The Flask server binds strictly to `127.0.0.1` and sends `Cache-Control: no-store` on `/api/*`.
2. **CSV Formula-Injection Neutralization:** Register exports (`export.csv`) prefix cells beginning with `=`, `+`, `-`, `@`, `\t`, or `\r` with `'` before serialization.
3. **Command & Path Hygiene:** Rust validates inputs against control characters (`\0`, `\r`, `\n`), spawns binaries via direct `Command::new` argv arrays without `cmd /c`, and verifies configured paths exist before launch or restore.
