use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{bail, Result};
use colored::Colorize;
use elytra_domain as core;

use crate::cli::SourceArg;
use crate::config::Config;
use crate::corex;
use crate::ui;

#[allow(clippy::too_many_arguments)]
pub fn run(
    name: Option<String>,
    account: Option<String>,
    memory: Option<u32>,
    java: Option<PathBuf>,
    width: Option<u32>,
    height: Option<u32>,
    follow: bool,
    dry_run: bool,
    game_dir: &Path,
    source: Option<SourceArg>,
    config: &mut Config,
) -> Result<()> {
    corex::sync_downloader(game_dir, source)?;
    let instance = super::resolve_instance(name, game_dir, config)?;
    let (auth_mode, username, uuid, access_token, xuid) =
        super::account::resolve_for_launch(account.as_deref(), config)?;

    let mut options = core::persist::launch_options();
    if let Some(mb) = memory.or(config.memory) {
        options.memory = core::launcher::model::MemoryMode::Custom(mb);
    }
    if let (Some(w), Some(h)) = (width, height) {
        options.window_size = core::launcher::model::WindowSize::Custom(w, h);
    }
    core::persist::save_launch_options(&options).map_err(|e| anyhow::anyhow!("{e}"))?;
    if let Some(java) = &java {
        core::jdk::config::save(&core::jdk::model::JdkOptions {
            selection: core::jdk::model::JdkSelection::Manual {
                path: java.to_string_lossy().into_owned(),
            },
        })
        .map_err(corex::core_err)?;
    }

    ui::step(format!(
        "Launching `{instance}` as {username} ({auth_mode})"
    ));
    let generation = core::launcher::process::begin_launch();
    let prep = core::util::block_on(core::launcher::process::prepare_launch(
        &instance,
        auth_mode,
        &username,
        &access_token,
        &uuid,
        &xuid,
    ))
    .map_err(corex::core_err)?;

    let java_string = prep.java_path.to_string_lossy().into_owned();
    match core::launcher::compat::check(
        &prep.version_json,
        prep.java_major,
        &java_string,
        options.disable_launch_wrapper,
    ) {
        core::launcher::compat::JavaCompat::Ok => {}
        core::launcher::compat::JavaCompat::Warn(msg) => ui::warn(msg),
        core::launcher::compat::JavaCompat::Block(msg) => bail!(msg),
    }
    ui::info(format!("Java: {java_string}"));

    core::launcher::process::ensure_game_ready(&prep.version_json, &prep.mc_dir, &instance)
        .map_err(corex::core_err)?;

    let mut auth = prep.auth;
    core::launcher::skin::apply_offline_skin(&mut auth);
    let user_properties = core::launcher::skin::build_user_properties(&auth);
    let instance_dir = prep.mc_dir.join("versions").join(&instance);
    core::launcher::env::apply_game_language(&instance_dir, &options.game_language);

    let command = core::launcher::args::build_launch_command(
        &prep.java_path,
        &prep.version_json,
        &core::launcher::args::LaunchRequest {
            version_dir_name: &instance,
            mc_dir: &prep.mc_dir,
            config: &prep.launcher_config,
            auth: &auth,
            java_major_version: prep.java_major,
            user_properties: &user_properties,
        },
    );

    if dry_run {
        ui::header("Launch command (dry run)");
        println!("{}", command.java_path.display().to_string().bright_green());
        for arg in &command.args {
            println!("  {}", arg.bright_black());
        }
        return Ok(());
    }

    let log_path = prep.mc_dir.join("logs").join("elytra-launch.log");
    let exited: Arc<Mutex<Option<Option<i32>>>> = Arc::new(Mutex::new(None));
    let exited_cb = exited.clone();
    let pid = core::launcher::process::spawn_and_watch(
        core::launcher::process::SpawnRequest {
            args: &command.args,
            game_dir: &instance_dir,
            log_path: &log_path,
            process_priority: prep.launcher_config.process_priority,
        },
        move |_pid| {},
        move |_pid, code, _report, _cause| {
            *exited_cb.lock().unwrap() = Some(code);
        },
    )
    .map_err(corex::core_err)?;
    if !core::launcher::process::note_launched(generation, pid) {
        ui::warn("launch was cancelled while starting");
    }
    config.last_instance = Some(instance.clone());
    config.save()?;

    if !follow {
        ui::ok(format!("Game started (pid {pid})"));
        ui::dim(format!("Game log: {}", log_path.display()));
        ui::dim("Use --follow to stream output and wait for exit.");
        return Ok(());
    }

    ui::dim(format!("Streaming {} …", log_path.display()));
    let cancel_generation = generation;
    core::util::spawn(async move {
        #[cfg(unix)]
        {
            use tokio::signal::unix::{signal, SignalKind};
            if let (Ok(mut term), Ok(mut int)) = (
                signal(SignalKind::terminate()),
                signal(SignalKind::interrupt()),
            ) {
                tokio::select! {
                    _ = term.recv() => {},
                    _ = int.recv() => {},
                }
            }
        }
        #[cfg(not(unix))]
        {
            let _ = tokio::signal::ctrl_c().await;
        }
        core::launcher::process::request_cancel(cancel_generation);
    });
    let mut printed = 0usize;
    loop {
        let log = core::launcher::process::read_game_log(&prep.mc_dir, &instance);
        if log.len() > printed {
            for line in log[printed..].lines() {
                print_game_line(line);
            }
            printed = log.len();
        }
        let done = *exited.lock().unwrap();
        if let Some(code) = done {
            match code {
                Some(0) => ui::ok("Game exited cleanly"),
                Some(code) => ui::err(format!("Game exited with code {code}")),
                None => ui::warn("Game process terminated by signal"),
            }
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

fn print_game_line(line: &str) {
    if line.contains("/ERROR") || line.contains("Exception") {
        println!("{}", line.red());
    } else if line.contains("/WARN") {
        println!("{}", line.yellow());
    } else if line.contains("/INFO") {
        println!("{}", line.bright_white());
    } else {
        println!("{}", line.bright_black());
    }
}
