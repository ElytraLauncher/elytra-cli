use std::path::Path;

use anyhow::Result;
use elytra_domain as core;

use crate::config::Config;
use crate::corex;
use crate::ui;

pub fn run(game_dir: &Path, config: &Config) -> Result<()> {
    corex::sync_downloader(game_dir, None)?;
    let installed = core::game::version::dir::list_installed().map_err(corex::core_err)?;
    if installed.is_empty() {
        ui::warn("No instances installed");
        ui::dim("Get started: elytra-cli install");
        return Ok(());
    }
    let default = super::resolve_instance(None, game_dir, config).ok();
    let rows: Vec<Vec<String>> = installed
        .iter()
        .map(|info| {
            vec![
                if default.as_deref() == Some(info.name.as_str()) {
                    format!("{} ★", info.name)
                } else {
                    info.name.clone()
                },
                if info.loader.is_empty() {
                    "vanilla".to_string()
                } else {
                    info.loader.clone()
                },
                game_dir
                    .join("versions")
                    .join(&info.name)
                    .display()
                    .to_string(),
            ]
        })
        .collect();
    ui::header("Installed instances");
    ui::table(&["INSTANCE", "LOADER", "PATH"], &rows);
    Ok(())
}
