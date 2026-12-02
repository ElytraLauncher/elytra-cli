//! End-to-end tests driving the real `elytra-cli` binary against real downloads
//! and, optionally, a real Minecraft launch.
//!
//! Environment gates:
//! - `ELYTRA_E2E=1`        run the suite (otherwise it skips)
//! - `ELYTRA_E2E_LAUNCH=1` additionally launch the game for real (unix + DISPLAY)
//! - `ELYTRA_E2E_VERSION`  version to install (default: latest release)
//! - `ELYTRA_E2E_SOURCE`   mirror | official | auto (default: mirror)
//! - `ELYTRA_E2E_SEED`     existing .minecraft to copy versions/libraries/assets from

use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_elytra-cli");
const ACCOUNT: &str = "E2EPlayer";
#[cfg(unix)]
const READY_MARKER: &str = "Sound engine started";

fn env_flag(key: &str) -> bool {
    std::env::var(key).map(|v| v == "1").unwrap_or(false)
}

struct Sandbox {
    _tmp: tempfile::TempDir,
    game: PathBuf,
    cfg: PathBuf,
    source: String,
}

impl Sandbox {
    fn new() -> Self {
        let tmp = tempfile::tempdir().expect("tempdir");
        let game = tmp.path().join("minecraft");
        let cfg = tmp.path().join("config");
        std::fs::create_dir_all(&game).unwrap();
        std::fs::create_dir_all(&cfg).unwrap();
        let source = std::env::var("ELYTRA_E2E_SOURCE").unwrap_or_else(|_| "mirror".into());
        let sb = Self {
            _tmp: tmp,
            game,
            cfg,
            source,
        };
        if let Ok(seed) = std::env::var("ELYTRA_E2E_SEED") {
            for dir in ["versions", "libraries", "assets"] {
                let from = Path::new(&seed).join(dir);
                if from.is_dir() {
                    copy_dir(&from, &sb.game.join(dir));
                }
            }
        }
        sb
    }

    fn cmd(&self, args: &[&str]) -> Command {
        let mut c = Command::new(BIN);
        c.arg("--source").arg(&self.source);
        c.args(args);
        c.env("ELYTRA_CONFIG_DIR", &self.cfg)
            .env("ELYTRA_GAME_DIR", &self.game)
            .env("NO_COLOR", "1");
        c
    }

    fn run(&self, args: &[&str]) -> (bool, String) {
        let out = self.cmd(args).output().expect("spawn elytra-cli");
        let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
        text.push_str(&String::from_utf8_lossy(&out.stderr));
        eprintln!("$ elytra-cli {}\n{text}", args.join(" "));
        (out.status.success(), text)
    }

    fn ok(&self, args: &[&str]) -> String {
        let (success, text) = self.run(args);
        assert!(success, "command failed: {:?}\n{text}", args);
        text
    }

    fn last_instance(&self) -> String {
        let text = std::fs::read_to_string(self.cfg.join("config.toml")).expect("config.toml");
        let value: toml::Value = toml::from_str(&text).expect("parse config");
        value["last_instance"]
            .as_str()
            .expect("last_instance")
            .to_string()
    }
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let ty = entry.file_type().unwrap();
        let dest = to.join(entry.file_name());
        if ty.is_dir() {
            copy_dir(&entry.path(), &dest);
        } else if ty.is_file() {
            std::fs::copy(entry.path(), dest).unwrap();
        }
    }
}

#[test]
fn full_flow() {
    if !env_flag("ELYTRA_E2E") {
        eprintln!("skipping e2e (set ELYTRA_E2E=1 to run)");
        return;
    }
    let sb = Sandbox::new();

    let doctor = sb.ok(&["doctor"]);
    assert!(doctor.contains("Game directory is writable"), "{doctor}");
    assert!(doctor.contains("Network OK"), "{doctor}");
    let java = sb.ok(&["java", "list"]);
    assert!(java.contains("runtime(s) detected"), "{java}");
    if let Ok(home) = std::env::var("JAVA_HOME") {
        let exe = std::path::Path::new(&home)
            .join("bin")
            .join(if cfg!(windows) { "java.exe" } else { "java" });
        let pinned = sb.ok(&["java", "use", &exe.to_string_lossy()]);
        assert!(pinned.contains("Java pinned to"), "{pinned}");
    }

    sb.ok(&["account", "add-offline", ACCOUNT]);
    let accounts = sb.ok(&["account", "list"]);
    assert!(accounts.contains(ACCOUNT), "{accounts}");
    assert!(accounts.contains("offline"), "{accounts}");
    sb.ok(&["account", "use", ACCOUNT]);

    let versions = sb.ok(&["versions"]);
    assert!(versions.contains("Latest release:"), "{versions}");

    let pinned = std::env::var("ELYTRA_E2E_VERSION").ok();
    let mut install_args = vec!["install"];
    if let Some(v) = &pinned {
        install_args.push(v.as_str());
    }
    let installed = sb.ok(&install_args);
    assert!(installed.contains("installed"), "{installed}");
    let instance = sb.last_instance();
    let inst = instance.as_str();
    let list = sb.ok(&["list"]);
    assert!(list.contains(inst), "{list}");

    let intact = sb.ok(&["repair", inst]);
    assert!(intact.contains("nothing to repair"), "{intact}");
    let client_jar = sb
        .game
        .join("versions")
        .join(inst)
        .join(format!("{inst}.jar"));
    assert!(client_jar.is_file(), "client jar missing after install");
    std::fs::remove_file(&client_jar).unwrap();
    let repaired = sb.ok(&["repair", inst]);
    assert!(repaired.contains("missing file(s)"), "{repaired}");
    assert!(repaired.contains("repaired"), "{repaired}");
    assert!(
        client_jar.is_file(),
        "repair did not restore the client jar"
    );

    let world = sb
        .game
        .join("versions")
        .join(inst)
        .join("saves")
        .join("E2EWorld");
    std::fs::create_dir_all(&world).unwrap();
    std::fs::write(world.join("level.dat"), b"e2e").unwrap();
    let backup = sb.ok(&["backup", inst]);
    assert!(backup.contains("Backup complete:"), "{backup}");

    let dry = sb.ok(&["launch", inst, "--dry-run"]);
    assert!(dry.contains("net.minecraft.client.main.Main"), "{dry}");

    let (bad_install, text) = sb.run(&["install", "elytra-no-such-version-xyz"]);
    assert!(!bad_install, "{text}");
    assert!(text.contains("not found in manifest"), "{text}");
    let (bad_launch, text) = sb.run(&["launch", "elytra-no-such-instance"]);
    assert!(!bad_launch, "{text}");

    if env_flag("ELYTRA_E2E_LAUNCH") {
        real_launch(&sb, inst);
    } else {
        eprintln!("skipping real launch (set ELYTRA_E2E_LAUNCH=1)");
    }

    sb.ok(&["account", "remove", ACCOUNT]);
    eprintln!("E2E PASS");
}

#[cfg(unix)]
fn real_launch(sb: &Sandbox, instance: &str) {
    use std::io::{BufRead, BufReader};
    use std::os::unix::process::CommandExt;
    use std::process::Stdio;
    use std::sync::{mpsc, Arc, Mutex};
    use std::time::{Duration, Instant};

    if std::env::var("DISPLAY").is_err() {
        eprintln!("skipping real launch: DISPLAY not set");
        return;
    }
    // 种子带入的旧 latest.log 会被 --follow 优先读到，清掉以免 READY_MARKER 命中历史内容
    let _ = std::fs::remove_dir_all(sb.game.join("versions").join(instance).join("logs"));
    let mut child = sb
        .cmd(&["launch", instance, "--follow", "--memory", "2048"])
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        // 无声卡时 OpenAL 打开设备失败会关闭声音引擎，就绪标记不可达；强制 null 驱动
        .env("ALSOFT_DRIVERS", "null")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .spawn()
        .expect("spawn launch");
    let pid = child.id();
    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    let (tx, rx) = mpsc::channel::<String>();
    let err_buf = Arc::new(Mutex::new(String::new()));
    {
        let err_buf = err_buf.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(stderr).lines() {
                match line {
                    Ok(l) => err_buf.lock().unwrap().push_str(&format!("{l}\n")),
                    Err(_) => break,
                }
            }
        });
    }
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            match line {
                Ok(l) => {
                    if tx.send(l).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });

    let deadline = Instant::now() + Duration::from_secs(420);
    let mut lines: Vec<String> = Vec::new();
    let mut ready = false;
    while Instant::now() < deadline {
        match rx.recv_timeout(deadline - Instant::now()) {
            Ok(line) => {
                eprintln!("[launch] {line}");
                let hit = line.contains(READY_MARKER);
                lines.push(line);
                if hit {
                    ready = true;
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let terminate = || {
        let _ = Command::new("kill")
            .arg("-TERM")
            .arg(format!("-{pid}"))
            .status();
    };
    if !ready {
        terminate();
        let _ = child.wait();
        let tail: Vec<String> = lines.iter().rev().take(40).rev().cloned().collect();
        panic!(
            "game never reached '{READY_MARKER}'\nstdout tail:\n{}\nstderr:\n{}",
            tail.join("\n"),
            err_buf.lock().unwrap()
        );
    }
    std::thread::sleep(Duration::from_secs(3));
    terminate();
    let exit = wait_timeout(&mut child, Duration::from_secs(60));
    while let Ok(line) = rx.recv_timeout(Duration::from_secs(2)) {
        lines.push(line);
    }
    let all = lines.join("\n");
    let stderr_text = err_buf.lock().unwrap().clone();
    assert!(
        exit.map(|s| s.success()).unwrap_or(false),
        "CLI did not exit cleanly after cancel\n{all}\n{stderr_text}"
    );
    assert!(all.contains(READY_MARKER), "{all}");
    assert!(
        !all.contains("launch was cancelled while starting"),
        "healthy launch must not report cancellation\n{all}"
    );
    assert!(
        all.contains("terminated by signal") || all.contains("exited cleanly"),
        "{all}"
    );
    assert!(
        sb.game.join("logs").join("elytra-launch.log").is_file(),
        "game log not written"
    );
    eprintln!("real launch OK: reached '{READY_MARKER}', cancelled cleanly");
}

#[cfg(unix)]
fn wait_timeout(
    child: &mut std::process::Child,
    limit: std::time::Duration,
) -> Option<std::process::ExitStatus> {
    let deadline = std::time::Instant::now() + limit;
    while std::time::Instant::now() < deadline {
        if let Ok(Some(status)) = child.try_wait() {
            return Some(status);
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let _ = child.kill();
    let _ = child.wait();
    None
}

#[cfg(not(unix))]
fn real_launch(_sb: &Sandbox, _instance: &str) {
    eprintln!("real launch e2e is unix-only; skipping on this platform");
}
