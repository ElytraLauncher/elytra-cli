use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{bail, Result};
use elytra_domain as core;
use elytra_domain::task::EventSink;
use indicatif::ProgressBar;
use serde_json::Value;

use crate::cli::SourceArg;
use crate::ui;

pub fn init(game_dir: &Path) -> Result<tokio::runtime::Runtime> {
    core::host::init(core::host::Config {
        identity: core::host::Identity {
            app_name: "elytra-cli".into(),
            app_version: env!("CARGO_PKG_VERSION").into(),
            launcher_brand: "elytra-cli".into(),
            config_dir_name: "elytra-cli".into(),
            keychain_service: "elytra-cli".into(),
            ..Default::default()
        },
        paths: core::host::Paths {
            config_root: Some(
                crate::config::config_path()
                    .parent()
                    .map(Path::to_path_buf)
                    .unwrap_or_else(|| PathBuf::from(".")),
            ),
            game_dir_base: Some(game_dir.to_path_buf()),
            downloads_dir: None,
        },
    })
    .map_err(|e| anyhow::anyhow!("{}", err_text(&e)))?;
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    core::util::set_handle(rt.handle().clone());
    Ok(rt)
}

pub fn sync_downloader(
    game_dir: &Path,
    source: Option<SourceArg>,
) -> Result<core::config::downloader::DownloaderConfig> {
    let mut cfg = core::persist::downloader_config();
    cfg.minecraft_dir = game_dir.to_string_lossy().into_owned();
    if let Some(source) = source {
        use core::config::downloader::{DownloadSourceMode, JdkSourceMode};
        let (game, jdk) = match source {
            SourceArg::Auto => (DownloadSourceMode::Auto, JdkSourceMode::Auto),
            SourceArg::Mirror => (DownloadSourceMode::MirrorOnly, JdkSourceMode::MirrorOnly),
            SourceArg::Official => (
                DownloadSourceMode::OfficialOnly,
                JdkSourceMode::OfficialOnly,
            ),
        };
        cfg.game_source_mode = game;
        cfg.community_source_mode = game;
        cfg.jdk_source_mode = jdk;
    }
    core::persist::save_downloader_config(&cfg).map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(cfg)
}

/// CoreError legacy protocol: line 1 key, line 2 human fallback, rest detail.
pub fn err_text(error: &core::error::CoreError) -> String {
    let raw = error.to_string();
    let mut lines = raw.lines();
    let first = lines.next().unwrap_or("");
    if first.starts_with("@i18n:") {
        let fallback = lines.next().unwrap_or("");
        let detail = lines.collect::<Vec<_>>().join("\n");
        if detail.trim().is_empty() {
            fallback.to_string()
        } else {
            format!("{fallback}\n{detail}")
        }
    } else {
        raw
    }
}

pub fn core_err(error: core::error::CoreError) -> anyhow::Error {
    anyhow::anyhow!("{}", err_text(&error))
}

type TermState = Option<(String, Option<String>)>;

pub struct TaskSink {
    pb: ProgressBar,
    term: Arc<Mutex<TermState>>,
    phase: Mutex<String>,
    steps: Mutex<Vec<(String, String)>>,
}

impl TaskSink {
    pub fn new(label: &str) -> Arc<Self> {
        Arc::new(Self {
            pb: ui::progress(0, label),
            term: Arc::new(Mutex::new(None)),
            phase: Mutex::new(String::new()),
            steps: Mutex::new(Vec::new()),
        })
    }
}

impl EventSink for TaskSink {
    fn send(&self, event: &'static str, payload: Value) {
        if event != core::events::TASK_PROGRESS {
            return;
        }
        let status = payload["status"].as_str().unwrap_or("");
        let total = payload["total_bytes"].as_u64().unwrap_or(0);
        let done = payload["completed_bytes"].as_u64().unwrap_or(0);
        if total > 0 {
            self.pb.set_length(total);
            self.pb.set_position(done.min(total));
        } else {
            self.pb.set_length(100);
            self.pb
                .set_position(payload["progress"].as_u64().unwrap_or(0).min(100));
        }
        let phase = payload["current_phase"].as_str().unwrap_or("").to_string();
        if !phase.is_empty() {
            let mut current = self.phase.lock().unwrap();
            if *current != phase {
                *current = phase.clone();
                drop(current);
                ui::dim(format!("… {phase}"));
            }
        }
        if let Some(steps) = payload["steps"].as_array() {
            let mut seen = self.steps.lock().unwrap();
            for step in steps {
                let name = step["name"].as_str().unwrap_or("").to_string();
                let state = step["status"].as_str().unwrap_or("").to_string();
                let previous = seen
                    .iter()
                    .find(|(n, _)| *n == name)
                    .map(|(_, s)| s.clone());
                if previous.as_deref() != Some(state.as_str()) {
                    seen.retain(|(n, _)| *n != name);
                    seen.push((name.clone(), state.clone()));
                    match state.as_str() {
                        "done" => ui::ok(name),
                        "error" => ui::err(name),
                        _ => {}
                    }
                }
            }
        }
        if matches!(status, "done" | "error" | "cancelled") {
            *self.term.lock().unwrap() = Some((
                status.to_string(),
                payload["error"].as_str().map(str::to_string),
            ));
            self.pb.finish_and_clear();
        }
    }
}

pub fn wait_task(sink: &Arc<TaskSink>) -> Result<()> {
    loop {
        let terminal = sink.term.lock().unwrap().clone();
        if let Some((status, error)) = terminal {
            return match status.as_str() {
                "done" => Ok(()),
                "cancelled" => bail!("task cancelled"),
                _ => bail!(error.unwrap_or_else(|| "task failed".to_string())),
            };
        }
        std::thread::sleep(Duration::from_millis(120));
    }
}
