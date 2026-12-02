use std::path::Path;

use anyhow::Result;
use elytra_domain as core;

use crate::cli::SourceArg;
use crate::config::config_path;
use crate::corex;
use crate::ui;

pub fn run(game_dir: &Path, source: Option<SourceArg>) -> Result<()> {
    ui::header("Environment");
    ui::key_value("Config file", config_path().display().to_string());
    ui::key_value("Game directory", game_dir.display().to_string());
    let probe = game_dir.join(".elytra-write-probe");
    match std::fs::create_dir_all(game_dir).and_then(|_| std::fs::write(&probe, b"ok")) {
        Ok(()) => {
            let _ = std::fs::remove_file(&probe);
            ui::ok("Game directory is writable");
        }
        Err(error) => ui::err(format!("Game directory not writable: {error}")),
    }
    let jdks = core::jdk::scanner::auto_scan();
    if jdks.is_empty() {
        ui::warn("No Java runtime detected (install JDK 8/17/21/25)");
    } else {
        let newest = jdks.iter().max_by_key(|jdk| {
            jdk.version
                .split('.')
                .next()
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(0)
        });
        ui::ok(format!(
            "{} Java runtime(s); newest: {} ({})",
            jdks.len(),
            newest.map(|j| j.version.as_str()).unwrap_or("?"),
            newest.map(|j| j.path.as_str()).unwrap_or("?")
        ));
    }
    ui::step("Probing version manifest…");
    let cfg = corex::sync_downloader(game_dir, source)?;
    match core::util::block_on(core::game::version::manifest::fetch_version_list(&cfg)) {
        Ok(manifest) => ui::ok(format!(
            "Network OK — latest release {}",
            manifest.latest.release
        )),
        Err(error) => ui::err(format!(
            "Manifest fetch failed: {}",
            corex::err_text(&error)
        )),
    }
    Ok(())
}
