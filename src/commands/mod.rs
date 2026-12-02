pub mod account;
pub mod backup;
pub mod doctor;
pub mod install;
pub mod java;
pub mod launch;
pub mod list;
pub mod repair;
pub mod versions;

use std::path::Path;

use anyhow::Result;

use crate::cli::{Cli, Command};
use crate::config::Config;

pub fn dispatch(cli: &Cli, config: &mut Config, game_dir: &Path) -> Result<()> {
    match &cli.command {
        Command::Install { version, name } => {
            install::run(version.clone(), name.clone(), game_dir, cli.source, config)
        }
        Command::Launch {
            name,
            account,
            memory,
            java,
            width,
            height,
            follow,
            dry_run,
        } => launch::run(
            name.clone(),
            account.clone(),
            *memory,
            java.clone(),
            *width,
            *height,
            *follow,
            *dry_run,
            game_dir,
            cli.source,
            config,
        ),
        Command::List => list::run(game_dir, config),
        Command::Versions { all, search } => {
            versions::run(*all, search.clone(), game_dir, cli.source)
        }
        Command::Account { action } => account::run(action, config),
        Command::Java { action } => java::run(action),
        Command::Repair { name } => repair::run(name.clone(), game_dir, cli.source, config),
        Command::Backup { name } => backup::run(name.clone(), game_dir, config),
        Command::Doctor => doctor::run(game_dir, cli.source),
    }
}

pub fn resolve_instance(name: Option<String>, game_dir: &Path, config: &Config) -> Result<String> {
    if let Some(name) = name {
        return Ok(name);
    }
    if let Some(last) = &config.last_instance {
        if game_dir.join("versions").join(last).is_dir() {
            return Ok(last.clone());
        }
    }
    let installed =
        elytra_domain::game::version::dir::list_installed().map_err(crate::corex::core_err)?;
    match installed.len() {
        0 => anyhow::bail!("no instance installed yet — run `elytra-cli install` first"),
        1 => Ok(installed[0].name.clone()),
        _ => anyhow::bail!("several instances installed — pass a name (see `elytra-cli list`)"),
    }
}
