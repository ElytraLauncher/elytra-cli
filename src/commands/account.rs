use std::io::{BufRead, IsTerminal};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{anyhow, bail, Result};
use colored::Colorize;
use elytra_domain as core;
use elytra_domain::task::EventSink;
use serde_json::Value;

use crate::cli::AccountAction;
use crate::config::Config;
use crate::corex;
use crate::ui;

pub fn run(action: &AccountAction, config: &mut Config) -> Result<()> {
    match action {
        AccountAction::AddOffline { name } => {
            core::auth::offline::save(name).map_err(|e| anyhow!("{e}"))?;
            config.default_account = Some(name.clone());
            config.save()?;
            ui::ok(format!("Offline account `{name}` saved and set as default"));
        }
        AccountAction::AddExternal { server, user } => {
            let password = if std::io::stdin().is_terminal() {
                eprint!("{} ", "Password:".bright_cyan());
                rpassword::read_password()?
            } else {
                let mut line = String::new();
                std::io::stdin().lock().read_line(&mut line)?;
                line.trim_end().to_string()
            };
            let account =
                core::util::block_on(core::auth::external::login(server, user, &password))
                    .map_err(corex::core_err)?;
            core::auth::external::save(&account).map_err(|e| anyhow!("{e}"))?;
            config.default_account = Some(account.name.clone());
            config.save()?;
            ui::ok(format!("Signed in to {server} as {}", account.name));
        }
        AccountAction::LoginMicrosoft => {
            ui::step("Microsoft login — a browser window will open…");
            core::util::block_on(async {
                let state = core::auth::microsoft::generate_state().map_err(|e| anyhow!("{e}"))?;
                let pkce = core::auth::microsoft::generate_pkce().map_err(|e| anyhow!("{e}"))?;
                let listener = tokio::net::TcpListener::bind((
                    "127.0.0.1",
                    core::auth::microsoft::CALLBACK_PORT,
                ))
                .await?;
                let url = core::auth::microsoft::build_auth_url(&state, &pkce)
                    .map_err(|e| anyhow!("{e}"))?;
                ui::info("If the browser does not open, visit:");
                println!("{}", url.bright_cyan().underline());
                open_browser(&url);
                let sink: Arc<dyn EventSink> = Arc::new(MsSink);
                tokio::time::timeout(
                    Duration::from_secs(300),
                    core::auth::account::wait_callback(sink, listener, &state, &pkce),
                )
                .await
                .map_err(|_| anyhow!("login timed out after 5 minutes"))?;
                Ok::<(), anyhow::Error>(())
            })?;
            let account = core::util::block_on(core::auth::account::ensure_valid_account())
                .map_err(corex::core_err)?;
            config.default_account = Some(account.name.clone());
            config.save()?;
            ui::ok(format!("Signed in as {}", account.name));
        }
        AccountAction::List => {
            let offline = core::auth::offline::accounts();
            let external = core::auth::external::read_all();
            let ms = core::auth::model::read_all();
            if offline.is_empty() && external.is_empty() && ms.is_empty() {
                ui::warn("No accounts saved");
                ui::dim("elytra-cli account add-offline <name>");
                return Ok(());
            }
            ui::header("Accounts");
            let mut rows = Vec::new();
            for name in &offline {
                rows.push(vec![
                    name.clone(),
                    "offline".into(),
                    String::new(),
                    default_mark(config, name),
                ]);
            }
            for account in &external {
                rows.push(vec![
                    account.name.clone(),
                    "external".into(),
                    account.api_url.clone(),
                    default_mark(config, &account.name),
                ]);
            }
            for account in &ms {
                rows.push(vec![
                    account.name.clone(),
                    "microsoft".into(),
                    String::new(),
                    default_mark(config, &account.name),
                ]);
            }
            ui::table(&["NAME", "KIND", "SERVER", "DEFAULT"], &rows);
        }
        AccountAction::Use { name } => {
            if !known_accounts().contains(name) {
                bail!("account `{name}` not found");
            }
            config.default_account = Some(name.clone());
            config.save()?;
            ui::ok(format!("Default account set to `{name}`"));
        }
        AccountAction::Remove { name } => {
            if core::auth::offline::accounts().contains(name) {
                core::auth::offline::remove(name).map_err(|e| anyhow!("{e}"))?;
            } else if let Some(account) = core::auth::external::read_all()
                .iter()
                .find(|a| a.name == *name)
            {
                core::auth::external::remove(&account.api_url, &account.uuid)
                    .map_err(corex::core_err)?;
            } else if let Some(account) = core::auth::model::read_all()
                .iter()
                .find(|a| a.name == *name)
            {
                core::auth::model::remove(&account.uuid).map_err(corex::core_err)?;
            } else {
                bail!("account `{name}` not found");
            }
            if config.default_account.as_deref() == Some(name.as_str()) {
                config.default_account = None;
                config.save()?;
            }
            ui::ok(format!("Account `{name}` removed"));
        }
    }
    Ok(())
}

fn default_mark(config: &Config, name: &str) -> String {
    if config.default_account.as_deref() == Some(name) {
        "★".into()
    } else {
        String::new()
    }
}

fn known_accounts() -> Vec<String> {
    let mut names = core::auth::offline::accounts();
    names.extend(
        core::auth::external::read_all()
            .iter()
            .map(|a| a.name.clone()),
    );
    names.extend(core::auth::model::read_all().iter().map(|a| a.name.clone()));
    names
}

pub fn resolve_for_launch(
    account: Option<&str>,
    config: &Config,
) -> Result<(&'static str, String, String, String, String)> {
    let offline = core::auth::offline::accounts();
    let external = core::auth::external::read_all();
    let ms = core::auth::model::read_all();
    let name = match account
        .map(str::to_string)
        .or_else(|| config.default_account.clone())
    {
        Some(name) => name,
        None => {
            let mut all = offline.clone();
            all.extend(external.iter().map(|a| a.name.clone()));
            all.extend(ms.iter().map(|a| a.name.clone()));
            match all.len() {
                0 => {
                    ui::warn("No account configured — creating offline account `Player`");
                    core::auth::offline::save("Player").map_err(|e| anyhow!("{e}"))?;
                    "Player".to_string()
                }
                1 => all[0].clone(),
                _ => bail!("several accounts saved — pick one with --account or `account use`"),
            }
        }
    };
    if offline.contains(&name) {
        return Ok(("offline", name, String::new(), String::new(), String::new()));
    }
    if let Some(account) = external.iter().find(|a| a.name == name) {
        let fresh = core::util::block_on(core::auth::external::refresh_account(
            &account.api_url,
            &account.uuid,
        ))
        .map_err(corex::core_err)?;
        core::auth::external::save(&fresh).map_err(|e| anyhow!("{e}"))?;
        return Ok((
            "external",
            fresh.name,
            fresh.uuid,
            fresh.access_token,
            String::new(),
        ));
    }
    if let Some(account) = ms.iter().find(|a| a.name == name) {
        let fresh = core::util::block_on(core::auth::microsoft::refresh_login(account))
            .map_err(|e| anyhow!("{e}"))?;
        core::auth::model::save(&fresh).map_err(|e| anyhow!("{e}"))?;
        return Ok((
            "online",
            fresh.name,
            fresh.uuid,
            fresh.access_token,
            fresh.xuid,
        ));
    }
    bail!("account `{name}` not found")
}

struct MsSink;

impl EventSink for MsSink {
    fn send(&self, event: &'static str, payload: Value) {
        if event != core::events::MS_LOGIN_COMPLETE {
            return;
        }
        if payload["ok"].as_bool() == Some(true) {
            ui::ok("Microsoft authorization received");
        } else {
            ui::err(payload["error"].as_str().unwrap_or("login failed"));
        }
    }
}

fn open_browser(url: &str) {
    let result = if cfg!(target_os = "macos") {
        std::process::Command::new("open").arg(url).spawn()
    } else if cfg!(target_os = "windows") {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn()
    } else {
        std::process::Command::new("xdg-open").arg(url).spawn()
    };
    if result.is_err() {
        ui::warn("Could not open a browser automatically");
    }
}
