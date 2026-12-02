mod cli;
mod commands;
mod config;
mod corex;
mod ui;

use std::io::IsTerminal;

use clap::Parser;
use colored::Colorize;
use log::{Level, LevelFilter, Log, Metadata, Record};

struct CliLogger;

impl Log for CliLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= log::max_level()
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let line = format!("{}", record.args());
        match record.level() {
            Level::Error => eprintln!("{} {}", "core:".red().bold(), line.red()),
            Level::Warn => eprintln!("{} {}", "core:".yellow().bold(), line.yellow()),
            Level::Info => eprintln!("{} {}", "core:".cyan().bold(), line.cyan()),
            _ => eprintln!("{} {}", "core:".bright_black(), line.bright_black()),
        }
    }

    fn flush(&self) {}
}

fn init_logger() {
    let level = match std::env::var("ELYTRA_LOG").as_deref() {
        Ok("error") => LevelFilter::Error,
        Ok("info") => LevelFilter::Info,
        Ok("debug") | Ok("trace") => LevelFilter::Debug,
        _ => LevelFilter::Warn,
    };
    log::set_logger(&CliLogger).ok();
    log::set_max_level(level);
}

fn main() {
    let cli = cli::Cli::parse();
    if cli.no_color {
        colored::control::set_override(false);
    }
    init_logger();
    let mut config = config::Config::load().unwrap_or_else(|error| {
        ui::warn(format!("{error}"));
        config::Config::default()
    });
    let game_dir = config.game_dir(cli.game_dir.clone());
    if std::io::stdout().is_terminal() {
        ui::banner();
    }
    let runtime = match corex::init(&game_dir) {
        Ok(runtime) => runtime,
        Err(error) => {
            ui::err(format!("{error:#}"));
            std::process::exit(1);
        }
    };
    if let Err(error) = commands::dispatch(&cli, &mut config, &game_dir) {
        ui::err(format!("{error:#}"));
        std::process::exit(1);
    }
    // core 后台任务仍持有 runtime handle；drop 触发 shutdown 会让残留 timer panic，
    // 进程随即退出，直接交给 OS 回收。
    std::mem::forget(runtime);
}
