use std::io::IsTerminal;

use colored::{Color, Colorize};
use indicatif::{ProgressBar, ProgressDrawTarget, ProgressStyle};

pub fn banner() {
    let art = [
        " ███████╗██╗  ██╗   ██╗████████╗██████╗  █████╗ ",
        " ██╔════╝██║  ╚██╗ ██╔╝╚══██╔══╝██╔══██╗██╔══██╗",
        " █████╗  ██║   ╚████╔╝    ██║   ██████╔╝███████║",
        " ██╔══╝  ██║    ╚██╔╝     ██║   ██╔══██╗██╔══██║",
        " ███████╗███████╗██║      ██║   ██║  ██║██║  ██║",
        " ╚══════╝╚══════╝╚═╝      ╚═╝   ╚═╝  ╚═╝╚═╝  ╚═╝",
    ];
    let palette = [
        Color::Magenta,
        Color::BrightMagenta,
        Color::Blue,
        Color::BrightBlue,
        Color::Cyan,
        Color::BrightCyan,
    ];
    for (line, color) in art.iter().zip(palette) {
        println!("{}", line.color(color).bold());
    }
    println!(
        "{} {} {}",
        "✦".bright_yellow(),
        "elytra-cli".bright_cyan().bold(),
        format!("v{}", env!("CARGO_PKG_VERSION")).bright_black()
    );
    println!(
        "{}",
        "Minecraft launcher powered by elytra-core · Windows / Linux / macOS".bright_black()
    );
    println!();
}

pub fn ok(msg: impl AsRef<str>) {
    println!("{} {}", "✔".green().bold(), msg.as_ref().green());
}

pub fn info(msg: impl AsRef<str>) {
    println!("{} {}", "ℹ".cyan().bold(), msg.as_ref().cyan());
}

pub fn warn(msg: impl AsRef<str>) {
    println!("{} {}", "⚠".yellow().bold(), msg.as_ref().yellow());
}

pub fn err(msg: impl AsRef<str>) {
    eprintln!("{} {}", "✘".red().bold(), msg.as_ref().red());
}

pub fn step(msg: impl AsRef<str>) {
    println!(
        "{} {}",
        "➜".bright_magenta().bold(),
        msg.as_ref().bright_white().bold()
    );
}

pub fn dim(msg: impl AsRef<str>) {
    println!("{}", msg.as_ref().bright_black());
}

pub fn key_value(key: &str, value: impl AsRef<str>) {
    println!(
        "  {} {}",
        format!("{key}:").bright_blue(),
        value.as_ref().bright_white()
    );
}

pub fn header(title: &str) {
    println!();
    println!("{}", format!("── {title} ──").bright_cyan().bold());
}

pub fn table(headers: &[&str], rows: &[Vec<String>]) {
    let mut widths: Vec<usize> = headers.iter().map(|h| h.len()).collect();
    for row in rows {
        for (i, cell) in row.iter().enumerate() {
            widths[i] = widths[i].max(cell.chars().count());
        }
    }
    let head: Vec<String> = headers
        .iter()
        .enumerate()
        .map(|(i, h)| format!("{:<w$}", h, w = widths[i]))
        .collect();
    println!("{}", head.join("  ").bright_cyan().bold());
    println!(
        "{}",
        widths
            .iter()
            .map(|w| "─".repeat(*w))
            .collect::<Vec<_>>()
            .join("──")
            .bright_black()
    );
    for row in rows {
        let cells: Vec<String> = row
            .iter()
            .enumerate()
            .map(|(i, c)| format!("{:<w$}", c, w = widths[i]))
            .collect();
        println!("{}", cells.join("  "));
    }
}

pub fn is_tty() -> bool {
    std::io::stderr().is_terminal()
}

pub fn progress(total: u64, label: &str) -> ProgressBar {
    let pb = ProgressBar::new(total);
    if !is_tty() {
        pb.set_draw_target(ProgressDrawTarget::hidden());
    }
    pb.set_style(
        ProgressStyle::with_template(
            "{spinner:.green} {msg:.cyan} [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta})",
        )
        .expect("valid template")
        .progress_chars("█▓▒░"),
    );
    pb.set_message(label.to_string());
    pb
}
