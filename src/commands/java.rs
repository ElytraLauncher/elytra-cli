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
            if !path.exists() {
                bail!("path does not exist: {}", path.display());
            }
            core::jdk::config::save(&core::jdk::model::JdkOptions {
                selection: core::jdk::model::JdkSelection::Manual {
                    path: path.to_string_lossy().into_owned(),
                },
            })
            .map_err(corex::core_err)?;
            ui::ok(format!("Java pinned to {}", path.display()));
        }
    }
    Ok(())
}
