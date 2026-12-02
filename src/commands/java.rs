use std::path::{Path, PathBuf};

use anyhow::{bail, Result};
use elytra_domain as core;

use crate::cli::JavaAction;
use crate::corex;
use crate::ui;

pub fn run(action: &JavaAction) -> Result<()> {
    match action {
        JavaAction::List => {
            ui::step("Scanning Java runtimes…");
            let jdks = core::jdk::scanner::auto_scan();
            core::jdk::config::register_scanned(jdks.clone());
            if jdks.is_empty() {
                ui::warn("No Java runtime detected");
                ui::dim("Install a JDK (8/17/21/25) or pin one with `elytra-cli java use <path>`");
                return Ok(());
            }
            let rows: Vec<Vec<String>> = jdks
                .iter()
                .map(|jdk| {
                    vec![
                        jdk.path.clone(),
                        jdk.version.clone(),
                        jdk.vendor.clone(),
                        jdk.bits.to_string(),
                    ]
                })
                .collect();
            ui::header("Java runtimes");
            ui::table(&["PATH", "VERSION", "VENDOR", "BITS"], &rows);
            ui::ok(format!("{} runtime(s) detected", jdks.len()));
        }
        JavaAction::Use { path } => {
            let home = pin_java(path)?;
            ui::ok(format!("Java pinned to {}", home.display()));
        }
    }
    Ok(())
}

/// core 的 Manual 选择按 JAVA_HOME 精确匹配扫描缓存，可执行文件路径须归一化并注册。
pub fn pin_java(path: &Path) -> Result<PathBuf> {
    let home = normalize_java_home(path)?;
    let home_str = home.to_string_lossy().into_owned();
    let found = core::jdk::scanner::scan_custom_dir(&home_str).map_err(corex::core_err)?;
    core::jdk::config::register_scanned(found);
    core::jdk::config::save(&core::jdk::model::JdkOptions {
        selection: core::jdk::model::JdkSelection::Manual { path: home_str },
    })
    .map_err(corex::core_err)?;
    Ok(home)
}

fn normalize_java_home(path: &Path) -> Result<PathBuf> {
    if !path.exists() {
        bail!("path does not exist: {}", path.display());
    }
    if path.is_file() {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();
        if name == "java" || name == "java.exe" {
            if let Some(home) = path.parent().and_then(|bin| bin.parent()) {
                return Ok(home.to_path_buf());
            }
        }
        bail!(
            "expected a Java home directory or bin/java executable: {}",
            path.display()
        );
    }
    Ok(path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_accepts_home_and_executable() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("jdk");
        std::fs::create_dir_all(home.join("bin")).unwrap();
        let exe = home
            .join("bin")
            .join(if cfg!(windows) { "java.exe" } else { "java" });
        std::fs::write(&exe, "").unwrap();
        assert_eq!(normalize_java_home(&home).unwrap(), home);
        assert_eq!(normalize_java_home(&exe).unwrap(), home);
        assert!(normalize_java_home(&dir.path().join("missing")).is_err());
    }
}
