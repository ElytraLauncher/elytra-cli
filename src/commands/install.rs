use std::path::Path;

use anyhow::{anyhow, Result};
use elytra_domain as core;

use crate::cli::SourceArg;
use crate::config::Config;
use crate::corex::{self, TaskSink};
use crate::ui;

pub fn run(
    version: Option<String>,
    name: Option<String>,
    game_dir: &Path,
    source: Option<SourceArg>,
    config: &mut Config,
) -> Result<()> {
    let cfg = corex::sync_downloader(game_dir, source)?;
    ui::step("Fetching version manifest…");
    let manifest = core::util::block_on(core::game::version::manifest::fetch_version_list(&cfg))
        .map_err(corex::core_err)?;
    let wanted = version.unwrap_or_else(|| manifest.latest.release.clone());
    let meta = manifest
        .versions
        .iter()
        .find(|m| m.id == wanted)
        .cloned()
        .ok_or_else(|| anyhow!("version `{wanted}` not found in manifest"))?;
    let instance = name.unwrap_or_else(|| meta.id.clone());
    ui::info(format!(
        "Installing Minecraft {} → instance `{}` ({})",
        meta.id,
        instance,
        game_dir.display()
    ));
    let sink = TaskSink::new("install");
    let task = core::task::DownloadTask {
        version_id: meta.id.clone(),
        version_url: meta.url.clone(),
        mc_version: meta.id.clone(),
        loader: None,
        optifine_patch: None,
        version_dir_name: Some(instance.clone()),
        fabric_api: None,
        display_name: Some(instance.clone()),
    };
    core::task::spawn_download(sink.clone(), task).map_err(corex::core_err)?;
    corex::wait_task(&sink)?;
    config.last_instance = Some(instance.clone());
    config.save()?;
    ui::ok(format!("Instance `{instance}` installed"));
    ui::dim(format!("Play it with: elytra-cli launch {instance}"));
    Ok(())
}
