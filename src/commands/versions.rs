use std::path::Path;

use anyhow::Result;
use elytra_domain as core;

use crate::cli::SourceArg;
use crate::corex;
use crate::ui;

pub fn run(
    all: bool,
    search: Option<String>,
    game_dir: &Path,
    source: Option<SourceArg>,
) -> Result<()> {
    let cfg = corex::sync_downloader(game_dir, source)?;
    ui::step("Fetching remote version list…");
    let manifest = core::util::block_on(core::game::version::manifest::fetch_version_list(&cfg))
        .map_err(corex::core_err)?;
    ui::ok(format!(
        "Latest release: {} · latest snapshot: {}",
        manifest.latest.release, manifest.latest.snapshot
    ));
    let needle = search.unwrap_or_default().to_lowercase();
    let matched: Vec<&core::game::version::model::VersionMeta> = manifest
        .versions
        .iter()
        .filter(|m| all || m.r#type == "release")
        .filter(|m| needle.is_empty() || m.id.to_lowercase().contains(&needle))
        .collect();
    let total = matched.len();
    let shown: Vec<&core::game::version::model::VersionMeta> = if needle.is_empty() && !all {
        matched.into_iter().take(30).collect()
    } else {
        matched
    };
    let rows: Vec<Vec<String>> = shown
        .iter()
        .map(|m| vec![m.id.clone(), m.r#type.clone(), m.release_time.clone()])
        .collect();
    ui::header("Remote versions");
    ui::table(&["ID", "TYPE", "RELEASED"], &rows);
    ui::dim(format!(
        "{total} match(es), showing {} — use --all / --search to widen",
        rows.len()
    ));
    Ok(())
}
