use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Help,
    Version,
    Preflight { services: Vec<String>, apps: Vec<String>, json: bool },
    VaultBackup { sources: Vec<String>, dest: String, keep: usize, force: bool, json: bool },
    VaultList { dest: String, json: bool },
    VaultRestore { snapshot: String, dest: String },
    Session { mode: String, json: bool },
    Launch { exe_path: String },
    Doctor { json: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliError {
    MissingOperand(String),
    InvalidFlag(String),
    UnknownCommand(String),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingOperand(m) => write!(f, "Missing operand: {m}"),
            Self::InvalidFlag(fl) => write!(f, "Unknown flag: {fl}"),
            Self::UnknownCommand(c) => write!(f, "Unknown command '{c}'. Run `clinicdesk --help`."),
        }
    }
}

fn clean_tok(raw: &str) -> Result<String, CliError> {
    let t = raw.trim();
    if t.is_empty() || t.contains(['\0', '\r', '\n']) {
        return Err(CliError::MissingOperand("empty or control-char argument".into()));
    }
    Ok(t.to_string())
}

fn split_csv(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn has_json(args: &[String]) -> Result<bool, CliError> {
    let mut json = false;
    for a in args {
        if a == "--json" { json = true; } else { return Err(CliError::InvalidFlag(a.into())); }
    }
    Ok(json)
}

pub fn parse_args(args: &[String]) -> Result<Action, CliError> {
    let Some(cmd) = args.first() else { return Ok(Action::Help) };
    let rest = &args[1..];
    match cmd.to_ascii_lowercase().as_str() {
        "-h" | "--help" | "help" => Ok(Action::Help),
        "-v" | "--version" | "version" => Ok(Action::Version),
        "preflight" => parse_preflight(rest),
        "vault" => parse_vault(rest),
        "session" => parse_session(rest),
        "launch" => {
            let p = rest.first().ok_or_else(|| CliError::MissingOperand("launch <exe_path>".into()))?;
            Ok(Action::Launch { exe_path: clean_tok(p)? })
        }
        "doctor" => Ok(Action::Doctor { json: has_json(rest)? }),
        other => Err(CliError::UnknownCommand(other.into())),
    }
}

fn parse_preflight(args: &[String]) -> Result<Action, CliError> {
    let (mut services, mut apps, mut json) = (Vec::new(), Vec::new(), false);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json = true,
            "--services" => { i += 1; services.extend(split_csv(&clean_tok(args.get(i).ok_or_else(|| CliError::MissingOperand("--services <list>".into()))?)?)); }
            "--apps" => { i += 1; apps.extend(split_csv(&clean_tok(args.get(i).ok_or_else(|| CliError::MissingOperand("--apps <paths>".into()))?)?)); }
            other => return Err(CliError::InvalidFlag(other.into())),
        }
        i += 1;
    }
    Ok(Action::Preflight { services, apps, json })
}

fn parse_vault(args: &[String]) -> Result<Action, CliError> {
    let Some(sub) = args.first() else {
        return Err(CliError::MissingOperand("vault <backup|list|restore>".into()));
    };
    let rest = &args[1..];
    match sub.to_ascii_lowercase().as_str() {
        "backup" => parse_vault_backup(rest),
        "list" => parse_vault_list(rest),
        "restore" => parse_vault_restore(rest),
        other => Err(CliError::UnknownCommand(format!("vault {other}"))),
    }
}

fn parse_vault_backup(args: &[String]) -> Result<Action, CliError> {
    let (mut sources, mut dest, mut keep, mut force, mut json) = (Vec::new(), None, 7usize, false, false);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--src" => { i += 1; sources.extend(split_csv(&clean_tok(args.get(i).ok_or_else(|| CliError::MissingOperand("--src <dirs>".into()))?)?)); }
            "--dest" => { i += 1; dest = Some(clean_tok(args.get(i).ok_or_else(|| CliError::MissingOperand("--dest <dir>".into()))?)?); }
            "--keep" => {
                i += 1;
                let k = clean_tok(args.get(i).ok_or_else(|| CliError::MissingOperand("--keep <N>".into()))?)?;
                keep = k.parse().map_err(|_| CliError::InvalidFlag(format!("invalid --keep: {k}")))?;
            }
            "--force" => force = true,
            "--json" => json = true,
            other => return Err(CliError::InvalidFlag(other.into())),
        }
        i += 1;
    }
    if sources.is_empty() {
        return Err(CliError::MissingOperand("vault backup --src <dir1,dir2> --dest <dir>".into()));
    }
    Ok(Action::VaultBackup {
        sources,
        dest: dest.ok_or_else(|| CliError::MissingOperand("--dest <dir>".into()))?,
        keep: keep.max(1),
        force,
        json,
    })
}

fn parse_vault_list(args: &[String]) -> Result<Action, CliError> {
    let (mut dest, mut json) = (None, false);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--dest" => { i += 1; dest = Some(clean_tok(args.get(i).ok_or_else(|| CliError::MissingOperand("--dest <dir>".into()))?)?); }
            "--json" => json = true,
            other => return Err(CliError::InvalidFlag(other.into())),
        }
        i += 1;
    }
    Ok(Action::VaultList {
        dest: dest.ok_or_else(|| CliError::MissingOperand("vault list --dest <dir>".into()))?,
        json,
    })
}

fn parse_vault_restore(args: &[String]) -> Result<Action, CliError> {
    let (mut snapshot, mut dest) = (None, None);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--snapshot" => { i += 1; snapshot = Some(clean_tok(args.get(i).ok_or_else(|| CliError::MissingOperand("--snapshot <zip>".into()))?)?); }
            "--dest" => { i += 1; dest = Some(clean_tok(args.get(i).ok_or_else(|| CliError::MissingOperand("--dest <dir>".into()))?)?); }
            other => return Err(CliError::InvalidFlag(other.into())),
        }
        i += 1;
    }
    Ok(Action::VaultRestore {
        snapshot: snapshot.ok_or_else(|| CliError::MissingOperand("--snapshot <zip>".into()))?,
        dest: dest.ok_or_else(|| CliError::MissingOperand("--dest <dir>".into()))?,
    })
}

fn parse_session(args: &[String]) -> Result<Action, CliError> {
    let (mut mode, mut json) = ("status".to_string(), false);
    for a in args {
        match a.as_str() {
            "--json" => json = true,
            "start" | "stop" | "status" => mode = a.clone(),
            f if f.starts_with('-') => return Err(CliError::InvalidFlag(f.into())),
            other => return Err(CliError::UnknownCommand(format!("session {other}"))),
        }
    }
    Ok(Action::Session { mode, json })
}

pub fn help_text() -> &'static str {
    "\
ClinicDesk Local Companion (clinicdesk) v1.0.0 — Offline Pre-Flight, Delta Vault & Launcher CLI

USAGE:
  clinicdesk preflight [--services A,B] [--apps P1,P2] [--json]
  clinicdesk vault backup --src D1,D2 --dest BK [--keep 7] [--force] [--json]
  clinicdesk vault list --dest BK [--json]
  clinicdesk vault restore --snapshot ZIP --dest OUT
  clinicdesk session <start|stop|status> [--json]
  clinicdesk launch <exe_path>
  clinicdesk doctor [--json]
"
}
