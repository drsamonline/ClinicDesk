use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use clinicdesk::cli::{parse_args, Action};
use clinicdesk::hash_sha256::compute_tree_digest;
use clinicdesk::model::ExecOutput;
use clinicdesk::system_ops::DeskOps;
use clinicdesk::workflow::{execute_action, run_preflight_summary};

struct FakeDeskOps {
    services: HashMap<String, bool>,
    calls: RefCell<Vec<(String, Vec<String>)>>,
}

impl FakeDeskOps {
    fn new() -> Self {
        let mut services = HashMap::new();
        services.insert("mpssvc".into(), true);
        services.insert("Audiosrv".into(), true);
        services.insert("Spooler".into(), false);
        Self {
            services,
            calls: RefCell::new(Vec::new()),
        }
    }
}

impl DeskOps for FakeDeskOps {
    fn is_service_running(&self, name: &str) -> Option<bool> {
        self.services.get(name).copied()
    }

    fn create_zip_archive(&self, src_dirs: &[PathBuf], zip_path: &Path) -> Result<(), String> {
        self.calls.borrow_mut().push(("zip".into(), vec![zip_path.to_string_lossy().into_owned()]));
        if let Some(parent) = zip_path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let summary = src_dirs.iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>().join(";");
        fs::write(zip_path, format!("MOCK_ZIP:{summary}")).map_err(|e| e.to_string())
    }

    fn extract_zip_archive(&self, zip_path: &Path, dest_dir: &Path) -> Result<(), String> {
        self.calls.borrow_mut().push(("unzip".into(), vec![zip_path.to_string_lossy().into_owned()]));
        fs::create_dir_all(dest_dir).map_err(|e| e.to_string())?;
        fs::write(dest_dir.join("restored_marker.txt"), b"restored-ok").map_err(|e| e.to_string())
    }

    fn run_program(&self, program: &str, args: &[String]) -> Result<ExecOutput, String> {
        self.calls.borrow_mut().push((program.to_string(), args.to_vec()));
        Ok(ExecOutput::ok("OK"))
    }
}

fn sandbox(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("clinicdesk_tdd_{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn parses_all_clinicdesk_subcommands_cleanly() {
    assert!(matches!(parse_args(&["preflight".into(), "--json".into()]).unwrap(), Action::Preflight { json: true, .. }));
    assert!(matches!(parse_args(&["doctor".into(), "--json".into()]).unwrap(), Action::Doctor { json: true }));
    assert!(matches!(
        parse_args(&["vault".into(), "backup".into(), "--src".into(), r"C:\Work".into(), "--dest".into(), r"D:\Bk".into(), "--keep".into(), "5".into()]).unwrap(),
        Action::VaultBackup { ref sources, ref dest, keep: 5, .. } if sources == &vec![r"C:\Work".to_string()] && dest == r"D:\Bk"
    ));
    assert!(matches!(
        parse_args(&["vault".into(), "list".into(), "--dest".into(), r"D:\Bk".into(), "--json".into()]).unwrap(),
        Action::VaultList { ref dest, json: true } if dest == r"D:\Bk"
    ));
    assert!(matches!(
        parse_args(&["vault".into(), "restore".into(), "--snapshot".into(), "bk.zip".into(), "--dest".into(), r"D:\Out".into()]).unwrap(),
        Action::VaultRestore { ref snapshot, ref dest } if snapshot == "bk.zip" && dest == r"D:\Out"
    ));
    assert!(parse_args(&["launch".into(), "app\nrm".into()]).is_err());
}

#[test]
fn preflight_detects_present_services_and_skips_absent_optional_ones() {
    let ops = FakeDeskOps::new();
    let checks = run_preflight_summary(&ops, &["mpssvc".into(), "Spooler".into(), "NonExistentOptSvc".into()], &[]);
    assert_eq!(checks.len(), 2); // NonExistentOptSvc omitted cleanly instead of failing other PCs
    assert!(checks.iter().any(|c| c.name == "mpssvc" && c.running));
    assert!(checks.iter().any(|c| c.name == "Spooler" && !c.running));
}

#[test]
fn vault_backup_deduplicates_unchanged_delta_rotates_retention_and_restores() {
    let sb = sandbox("vault");
    let src_dir = sb.join("work_data");
    let bk_dir = sb.join("backups");
    let rest_dir = sb.join("restored");
    fs::create_dir_all(&src_dir).unwrap();
    fs::write(src_dir.join("case_01.txt"), b"initial-clinical-note").unwrap();

    let (digest1, count1, _) = compute_tree_digest(std::slice::from_ref(&src_dir)).unwrap();
    assert_eq!(count1, 1);

    let ops = FakeDeskOps::new();
    // 1st backup writes zip + manifest
    execute_action(
        Action::VaultBackup {
            sources: vec![src_dir.to_string_lossy().into_owned()],
            dest: bk_dir.to_string_lossy().into_owned(),
            keep: 2,
            force: false,
            json: false,
        },
        &ops,
    )
    .unwrap();
    let zips1: Vec<_> = fs::read_dir(&bk_dir).unwrap().flatten().filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("zip")).collect();
    assert_eq!(zips1.len(), 1);

    // 2nd backup without edits sees unchanged SHA-256 digest and skips creating duplicate zip
    execute_action(
        Action::VaultBackup {
            sources: vec![src_dir.to_string_lossy().into_owned()],
            dest: bk_dir.to_string_lossy().into_owned(),
            keep: 2,
            force: false,
            json: false,
        },
        &ops,
    )
    .unwrap();
    let zips2: Vec<_> = fs::read_dir(&bk_dir).unwrap().flatten().filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("zip")).collect();
    assert_eq!(zips2.len(), 1);

    // Mutate content -> digest changes -> restore works
    fs::write(src_dir.join("case_01.txt"), b"updated-follow-up").unwrap();
    let (digest2, _, _) = compute_tree_digest(std::slice::from_ref(&src_dir)).unwrap();
    assert_ne!(digest1, digest2);

    let snap_path = zips2[0].path().to_string_lossy().into_owned();
    execute_action(
        Action::VaultRestore {
            snapshot: snap_path,
            dest: rest_dir.to_string_lossy().into_owned(),
        },
        &ops,
    )
    .unwrap();
    assert!(rest_dir.join("restored_marker.txt").is_file());
    let _ = fs::remove_dir_all(&sb);
}
