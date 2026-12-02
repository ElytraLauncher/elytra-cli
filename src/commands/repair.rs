use std::path::Path;

use anyhow::Result;
use elytra_domain as core;

use crate::cli::SourceArg;
use crate::config::Config;
use crate::corex::{self, TaskSink};
use crate::ui;

pub fn run(
    name: Option<String>,
    game_dir: &Path,
    source: Option<SourceArg>,
    config: &mut Config,
) -> Result<()> {
    corex::sync_downloader(game_dir, source)?;
    let instance = super::resolve_instance(name, game_dir, config)?;
    ui::step(format!("Scanning `{instance}` for missing files…"));
    let report = core::util::block_on(core::task::repair::scan_missing(&instance))
        .map_err(corex::core_err)?;
    let total = report.client_jar as usize
        + report.libraries as usize
        + report.assets as usize
        + report.natives as usize;
    if total == 0 {
        ui::ok("All files present — nothing to repair");
        return Ok(());
    }
    ui::warn(format!("{total} missing file(s) — repairing"));
    let steps = core::task::repair::repair_step_specs(&report);
    let sink = TaskSink::new("repair");
    let text =
        core::task::TaskText::new("task.backend.name.repair", &[("version", instance.clone())]);
    let spec = core::task::store::JobSpec::Repair {
        version_dir_name: instance.clone(),
    };
    let version = instance.clone();
    core::task::spawn_task_with_sink(
        sink.clone(),
        format!("Repair {instance}"),
        text,
        steps,
        spec,
        move |sink, cancel, progress| {
            core::util::spawn(async move {
                core::task::repair::run_repair_task(sink, &cancel, &progress, &version, report)
                    .await;
            });
        },
    )
    .map_err(corex::core_err)?;
    corex::wait_task(&sink)?;
    ui::ok(format!("Instance `{instance}` repaired"));
    Ok(())
}
