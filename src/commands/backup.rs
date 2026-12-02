use std::path::Path;

use anyhow::Result;
use elytra_domain as core;

use crate::config::Config;
use crate::corex;
use crate::ui;

pub fn run(name: Option<String>, game_dir: &Path, config: &mut Config) -> Result<()> {
    let instance = super::resolve_instance(name, game_dir, config)?;
    let instance_dir = game_dir.join("versions").join(&instance);
    ui::step(format!("Backing up saves of `{instance}`…"));
    let outcome = core::launcher::auto_tasks::backup::backup_saves(
        &instance_dir,
        &core::launcher::auto_tasks::model::BackupScope::All,
        5,
        &mut |done, total| ui::dim(format!("… {done}/{total}")),
    )
    .map_err(corex::core_err)?;
    ui::ok(format!(
        "Backup complete: {} world(s), {} file(s)",
        outcome.worlds, outcome.files
    ));
    ui::dim(format!("Stored at {}", outcome.dir.display()));
    Ok(())
}
