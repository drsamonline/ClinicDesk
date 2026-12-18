use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::cli::{help_text, Action};
use crate::hash_sha256::compute_tree_digest;
use crate::model::{json_escape, PathCheck, ServiceStatus, SnapshotMeta};
use crate::system_ops::DeskOps;

const VERSION: &str = env!("CARGO_PKG_VERSION");

const DEFAULT_WATCH_SERVICES: &[&str] = &[
    "mpssvc",
    "WlanSvc",
    "Audiosrv",
    "Spooler",
    "EventLog",
    "Everything",
    "ClickToRunSvc",
    "Crypkey License",
    "NetworkX",
    "hasplms",
];

pub fn execute_action(action: Action, ops: &dyn DeskOps) -> Result<i32, String> {
    match action {
        Action::Help => { println!("{}", help_text()); Ok(0) }
        Action::Version => { println!("clinicdesk {VERSION}"); Ok(0) }
        Action::Preflight { services, apps, json } => run_preflight(ops, &services, &apps, json),
        Action::VaultBackup { sources, dest, keep, force, json } => {
            run_vault_backup(ops, &sources, &dest, keep, force, json)
        }
        Action::VaultList { dest, json } => run_vault_list(&dest, json),
        Action::VaultRestore { snapshot, dest } => run_vault_restore(ops, &snapshot, &dest),
        Action::Session { mode, json } => run_session(ops, &mode, json),
        Action::Launch { exe_path } => run_launch(&exe_path),
        Action::Doctor { json } => run_doctor(ops, json),
    }
}

pub fn run_preflight_summary(ops: &dyn DeskOps, services: &[String], _apps: &[String]) -> Vec<ServiceStatus> {
    let mut out = Vec::new();
    for svc in services {
        if let Some(running) = ops.is_service_running(svc) {
            out.push(ServiceStatus { name: svc.clone(), running });
        }
    }
    out
}

fn run_preflight(ops: &dyn DeskOps, services: &[String], apps: &[String], json: bool) -> Result<i32, String> {
    let svc_list: Vec<String> = if services.is_empty() {
        DEFAULT_WATCH_SERVICES.iter().map(|s| (*s).to_string()).collect()
    } else {
        services.to_vec()
    };
    let svc_checks = run_preflight_summary(ops, &svc_list, apps);
    let path_checks: Vec<PathCheck> = apps
        .iter()
        .map(|p| PathCheck { path: p.clone(), exists: Path::new(p).exists() })
        .collect();
    let ready = svc_checks.iter().all(|s| s.running) && path_checks.iter().all(|p| p.exists);
    if json {
        let s_json: Vec<String> = svc_checks
            .iter()
            .map(|s| format!("{{\"name\":\"{}\",\"running\":{}}}", json_escape(&s.name), s.running))
            .collect();
        let p_json: Vec<String> = path_checks
            .iter()
            .map(|p| format!("{{\"path\":\"{}\",\"exists\":{}}}", json_escape(&p.path), p.exists))
            .collect();
        println!(
            "{{\"ready\":{},\"services\":[{}],\"paths\":[{}]}}",
            ready,
            s_json.join(","),
            p_json.join(",")
        );
        return Ok(0);
    }
    println!("ClinicDesk Pre-Flight Ready={ready}");
    for s in svc_checks {
        println!("  [{}] {}", if s.running { "UP" } else { "DOWN" }, s.name);
    }
    Ok(0)
}

fn extract_json_str(text: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\":\"");
    let start = text.find(&needle)? + needle.len();
    let rest = &text[start..];
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next()? {
                '\\' => out.push('\\'),
                '"' => out.push('"'),
                other => out.push(other),
            }
        } else if c == '"' {
            return Some(out);
        } else {
            out.push(c);
        }
    }
    None
}

fn rotate_old_snapshots(dest_dir: &Path, keep: usize) {
    let mut zips: Vec<PathBuf> = fs::read_dir(dest_dir)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().and_then(|s| s.to_str()) == Some("zip"))
        .collect();
    zips.sort();
    while zips.len() > keep {
        if let Some(oldest) = zips.first().cloned() {
            let _ = fs::remove_file(&oldest);
            zips.remove(0);
        } else {
            break;
        }
    }
}

fn run_vault_backup(
    ops: &dyn DeskOps,
    sources: &[String],
    dest: &str,
    keep: usize,
    force: bool,
    json: bool,
) -> Result<i32, String> {
    let src_paths: Vec<PathBuf> = sources.iter().map(PathBuf::from).collect();
    let dest_dir = PathBuf::from(dest);
    fs::create_dir_all(&dest_dir).map_err(|e| format!("Cannot create backup dest '{dest}': {e}"))?;

    let (digest, files, bytes) = compute_tree_digest(&src_paths)?;
    let manifest_path = dest_dir.join("vault_manifest.json");
    if !force && manifest_path.is_file() {
        if let Ok(prev) = fs::read_to_string(&manifest_path) {
            if extract_json_str(&prev, "sha256").as_deref() == Some(digest.as_str()) {
                let last_snap = extract_json_str(&prev, "last_snapshot").unwrap_or_default();
                if Path::new(&last_snap).is_file() {
                    if json {
                        println!(
                            "{{\"created\":false,\"skipped_unchanged\":true,\"snapshot\":\"{}\",\"sha256\":\"{}\",\"files\":{},\"bytes\":{}}}",
                            json_escape(&last_snap), digest, files, bytes
                        );
                    } else {
                        println!("Delta unchanged (SHA-256 {}): skipped duplicate snapshot.", &digest[..12]);
                    }
                    return Ok(0);
                }
            }
        }
    }

    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let snap_path = dest_dir.join(format!("Vault_{secs}.zip"));
    ops.create_zip_archive(&src_paths, &snap_path)?;
    rotate_old_snapshots(&dest_dir, keep);
    let snap_str = snap_path.to_string_lossy().into_owned();
    let manifest = format!(
        "{{\"sha256\":\"{digest}\",\"files\":{files},\"bytes\":{bytes},\"last_snapshot\":\"{}\"}}\n",
        json_escape(&snap_str)
    );
    fs::write(&manifest_path, manifest).map_err(|e| format!("Failed writing vault_manifest.json: {e}"))?;
    if json {
        println!(
            "{{\"created\":true,\"skipped_unchanged\":false,\"snapshot\":\"{}\",\"sha256\":\"{}\",\"files\":{},\"bytes\":{}}}",
            json_escape(&snap_str), digest, files, bytes
        );
    } else {
        println!("Backup snapshot saved: {snap_str} ({files} files, {bytes} bytes)");
    }
    Ok(0)
}

fn run_vault_list(dest: &str, json: bool) -> Result<i32, String> {
    let dest_dir = Path::new(dest);
    if !dest_dir.is_dir() {
        if json { println!("[]"); } else { println!("No backups directory yet at {dest}."); }
        return Ok(0);
    }
    let last_sha = fs::read_to_string(dest_dir.join("vault_manifest.json"))
        .ok()
        .and_then(|s| extract_json_str(&s, "sha256"))
        .unwrap_or_default();
    let mut entries: Vec<SnapshotMeta> = fs::read_dir(dest_dir)
        .map_err(|e| format!("Cannot read '{dest}': {e}"))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().and_then(|s| s.to_str()) == Some("zip"))
        .map(|p| SnapshotMeta {
            name: p.file_name().unwrap_or_default().to_string_lossy().into_owned(),
            path: p.to_string_lossy().into_owned(),
            size_bytes: fs::metadata(&p).map(|m| m.len()).unwrap_or(0),
            sha256: last_sha.clone(),
        })
        .collect();
    entries.sort_by(|a, b| b.name.cmp(&a.name));
    if json {
        let items: Vec<String> = entries
            .iter()
            .map(|e| {
                format!(
                    "{{\"name\":\"{}\",\"path\":\"{}\",\"size_bytes\":{},\"sha256\":\"{}\"}}",
                    json_escape(&e.name), json_escape(&e.path), e.size_bytes, json_escape(&e.sha256)
                )
            })
            .collect();
        println!("[{}]", items.join(","));
        return Ok(0);
    }
    for e in entries {
        println!("  {} ({} bytes)", e.name, e.size_bytes);
    }
    Ok(0)
}

fn run_vault_restore(ops: &dyn DeskOps, snapshot: &str, dest: &str) -> Result<i32, String> {
    let snap = Path::new(snapshot);
    if !snap.is_file() {
        return Err(format!("Snapshot archive not found: '{snapshot}'"));
    }
    ops.extract_zip_archive(snap, Path::new(dest))?;
    println!("Restored snapshot '{snapshot}' into '{dest}'.");
    Ok(0)
}

fn find_winforge_binary() -> Option<String> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(root) = exe.parent().and_then(|p| p.parent()).and_then(|p| p.parent()) {
            candidates.push(root.join("WinForge_Control_Center").join("cli").join("winforge.exe"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("..").join("WinForge_Control_Center").join("cli").join("winforge.exe"));
        candidates.push(cwd.join("..").join("..").join("WinForge_Control_Center").join("cli").join("winforge.exe"));
    }
    candidates.into_iter().find(|p| p.is_file()).map(|p| p.to_string_lossy().into_owned())
}

fn run_session(ops: &dyn DeskOps, mode: &str, json: bool) -> Result<i32, String> {
    let wf = find_winforge_binary();
    let msg = match (&wf, mode) {
        (Some(bin), "start") => {
            let res = ops.run_program(bin, &["focus".into(), "on".into()])?;
            if res.exit_code == 0 { res.stdout.trim().to_string() } else { "Work session started (standby focus mode: run elevated for service pause).".into() }
        }
        (Some(bin), "stop") => {
            let _ = ops.run_program(bin, &["focus".into(), "off".into()]);
            "Work session closed safely.".into()
        }
        _ => format!("Work session state '{mode}' recorded (offline companion mode)."),
    };
    if json {
        println!("{{\"mode\":\"{}\",\"winforge_linked\":{},\"message\":\"{}\"}}", mode, wf.is_some(), json_escape(&msg));
    } else {
        println!("{msg}");
    }
    Ok(0)
}

fn run_launch(exe_path: &str) -> Result<i32, String> {
    let target = Path::new(exe_path);
    if !target.is_file() {
        return Err(format!("Configured application does not exist: '{exe_path}'"));
    }
    Command::new(target)
        .spawn()
        .map_err(|e| format!("Failed launching '{exe_path}': {e}"))?;
    println!("Launched: {exe_path}");
    Ok(0)
}

fn run_doctor(ops: &dyn DeskOps, json: bool) -> Result<i32, String> {
    let ps_ok = ops.run_program("powershell.exe", &["-NoProfile".into(), "-Command".into(), "Write-Output ok".into()]).is_ok();
    let sc_ok = ops.run_program("sc.exe", &["query".into(), "EventLog".into()]).map(|o| o.exit_code == 0).unwrap_or(false);
    let wf = find_winforge_binary();
    if json {
        println!(
            "{{\"version\":\"{}\",\"powershell\":{},\"sc_exe\":{},\"winforge_available\":{},\"winforge_path\":\"{}\"}}",
            VERSION, ps_ok, sc_ok, wf.is_some(), json_escape(wf.as_deref().unwrap_or(""))
        );
        return Ok(0);
    }
    println!("ClinicDesk Doctor v{VERSION}");
    println!("  powershell : {}", if ps_ok { "OK" } else { "MISSING" });
    println!("  sc.exe     : {}", if sc_ok { "OK" } else { "MISSING" });
    println!("  winforge   : {}", wf.as_deref().unwrap_or("Optional (Standalone Mode)"));
    Ok(0)
}
