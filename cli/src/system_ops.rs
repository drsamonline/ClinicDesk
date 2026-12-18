use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

use crate::model::ExecOutput;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub trait DeskOps {
    fn is_service_running(&self, name: &str) -> Option<bool>;
    fn create_zip_archive(&self, src_dirs: &[PathBuf], zip_path: &Path) -> Result<(), String>;
    fn extract_zip_archive(&self, zip_path: &Path, dest_dir: &Path) -> Result<(), String>;
    fn run_program(&self, program: &str, args: &[String]) -> Result<ExecOutput, String>;
}

pub struct WindowsDeskOps;

fn ps_quote(p: &Path) -> Result<String, String> {
    let raw = p.to_string_lossy();
    if raw.contains(['\0', '\r', '\n']) {
        return Err("Invalid control characters in path".into());
    }
    Ok(format!("'{}'", raw.replace('\'', "''")))
}

impl DeskOps for WindowsDeskOps {
    fn is_service_running(&self, name: &str) -> Option<bool> {
        let out = self.run_program("sc.exe", &["query".into(), name.into()]).ok()?;
        if out.exit_code != 0 {
            return None; // Not installed on this workstation
        }
        Some(out.stdout.contains("RUNNING"))
    }

    fn create_zip_archive(&self, src_dirs: &[PathBuf], zip_path: &Path) -> Result<(), String> {
        if let Some(parent) = zip_path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("mkdir failed '{}': {e}", parent.display()))?;
        }
        let quoted_srcs: Vec<String> = src_dirs.iter().map(|p| ps_quote(p)).collect::<Result<_, _>>()?;
        let dst_q = ps_quote(zip_path)?;
        let ps = format!("Compress-Archive -LiteralPath @({}) -DestinationPath {dst_q} -Force", quoted_srcs.join(","));
        let res = self.run_program(
            "powershell.exe",
            &["-NoProfile".into(), "-NonInteractive".into(), "-Command".into(), ps],
        )?;
        if res.exit_code == 0 && zip_path.is_file() {
            Ok(())
        } else {
            Err(format!("Backup archive failed ({}): {}", res.exit_code, res.stderr.trim()))
        }
    }

    fn extract_zip_archive(&self, zip_path: &Path, dest_dir: &Path) -> Result<(), String> {
        fs::create_dir_all(dest_dir).map_err(|e| format!("mkdir failed '{}': {e}", dest_dir.display()))?;
        let zip_q = ps_quote(zip_path)?;
        let dst_q = ps_quote(dest_dir)?;
        let ps = format!("Expand-Archive -LiteralPath {zip_q} -DestinationPath {dst_q} -Force");
        let res = self.run_program(
            "powershell.exe",
            &["-NoProfile".into(), "-NonInteractive".into(), "-Command".into(), ps],
        )?;
        if res.exit_code == 0 {
            Ok(())
        } else {
            Err(format!("Restore extract failed ({}): {}", res.exit_code, res.stderr.trim()))
        }
    }

    fn run_program(&self, program: &str, args: &[String]) -> Result<ExecOutput, String> {
        let mut cmd = Command::new(program);
        cmd.args(args);
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        let out = cmd.output().map_err(|e| format!("Failed launching {program}: {e}"))?;
        Ok(ExecOutput {
            exit_code: out.status.code().unwrap_or(1),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        })
    }
}
