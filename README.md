# Elytra CLI

[![CI](https://github.com/ElytraLauncher/elytra-cli/actions/workflows/ci.yml/badge.svg)](https://github.com/ElytraLauncher/elytra-cli/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ElytraLauncher/elytra-cli)](https://github.com/ElytraLauncher/elytra-cli/releases)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-blue.svg)](LICENSE)

**English** | [简体中文](README.zh-CN.md)

A cross-platform command-line Minecraft launcher built on
[elytra-core](https://github.com/ElytraLauncher/elytra-core) — the same engine
that powers the Elytra Launcher GUI. One binary, no GUI dependencies: install,
launch, repair and back up Minecraft from your terminal on **Windows, Linux and
macOS**.

```
elytra-cli install            # download the latest release (mirror-accelerated)
elytra-cli account add-offline Steve
elytra-cli launch --follow    # play, with live game output
```

## Features

- 🌍 **Cross-platform** — prebuilt binaries for Linux (x86_64), Windows (x86_64)
  and macOS (Apple Silicon + Intel); identical commands everywhere.
- ⚡ **Fast downloads** — elytra-core's multi-threaded downloader with official /
  mirror / auto source selection (`--source`).
- 🔐 **Three auth modes** — offline accounts, third-party skin servers
  (LittleSkin, Ely.by, …) and Microsoft login via browser (PKCE).
- ☕ **Java management** — automatic JDK scan, per-version compatibility checks,
  or pin a runtime with `java use` / `launch --java`.
- 🩺 **Self-healing** — `repair` re-downloads missing/corrupt files, `doctor`
  checks your environment, `backup` snapshots your worlds.
- 🖥️ **Headless friendly** — `--dry-run` prints the exact JVM command line;
  `--follow` streams the game log and forwards Ctrl-C/SIGTERM to a clean shutdown.

## Installation

### Prebuilt binaries

Grab the archive for your platform from the
[latest release](https://github.com/ElytraLauncher/elytra-cli/releases/latest),
extract it and put `elytra-cli` (or `elytra-cli.exe`) on your `PATH`.

| Platform | Asset |
| --- | --- |
| Linux x86_64 | `elytra-cli-linux-x86_64.tar.gz` |
| Windows x86_64 | `elytra-cli-windows-x86_64.zip` |
| macOS Apple Silicon | `elytra-cli-macos-aarch64.tar.gz` |
| macOS Intel | `elytra-cli-macos-x86_64.tar.gz` |

### From source

Requires a recent stable Rust (tested with 1.99) and a C toolchain (elytra-core
uses native TLS/keychain bindings; on Linux install `clang`/`libclang` and
`pkg-config`):

```sh
cargo install --git https://github.com/ElytraLauncher/elytra-cli.git
# or clone + cargo build --release
```

A Java runtime is required to play (JDK 8/17/21/25 depending on the Minecraft
version). `elytra-cli doctor` tells you what is missing.

### Nix / NixOS

With flakes enabled:

```sh
nix run github:ElytraLauncher/elytra-cli               # run directly
nix profile install github:ElytraLauncher/elytra-cli   # install
```

The package wraps the binary with the OpenGL/Vulkan/OpenAL/X11 libraries the
game dlopens on NixOS and ships a default JDK 25 (`java use` still overrides
it). `nix develop` provides the Rust toolchain, `libclang` and the same
runtime libraries for building from source.

## Quick start

```sh
elytra-cli doctor                     # check Java, network, directories
elytra-cli install 1.21.4             # or omit the version for latest release
elytra-cli account add-offline Steve  # offline account
elytra-cli launch --follow            # launch and stream the game log
```

Useful extras:

```sh
elytra-cli versions --search 1.21     # browse remote versions
elytra-cli list                       # installed instances
elytra-cli launch --memory 4096 --width 1280 --height 720
elytra-cli launch --dry-run           # print the JVM command without launching
elytra-cli repair                     # fix missing files of the last instance
elytra-cli backup                     # snapshot worlds (keeps 5 backups)
elytra-cli java list                  # detected JDKs
elytra-cli java use /path/to/java     # pin a runtime
```

### Accounts

```sh
elytra-cli account add-offline Steve                     # offline / cracked
elytra-cli account add-external --server https://littleskin.cn/api/yggdrasil --user you@mail.com
elytra-cli account login-microsoft                       # opens your browser
elytra-cli account list                                  # ★ marks the default
elytra-cli account use Steve
elytra-cli account remove Steve
```

`launch --account <name>` overrides the default for a single run. External
accounts are refreshed automatically before launch.

## Global options

| Flag | Env | Meaning |
| --- | --- | --- |
| `--game-dir <dir>` | `ELYTRA_GAME_DIR` | Minecraft directory (default: per-OS data dir) |
| `--source <auto\|mirror\|official>` | — | Download source policy (default `auto`) |
| `--no-color` | `NO_COLOR` | Disable colors |
| — | `ELYTRA_CONFIG_DIR` | Override config directory (used by tests) |
| — | `ELYTRA_LOG` | Core log level on stderr (`error`/`warn`/`info`/`debug`) |

Config lives in `~/.config/elytra-cli/config.toml` (Linux),
`%APPDATA%\elytra-cli\config.toml` (Windows) or
`~/Library/Application Support/elytra-cli/config.toml` (macOS).

## Headless / CI usage

`--follow` works over SSH and in CI. On a headless Linux box provide an X server
and software GL:

```sh
xvfb-run -a -s "-screen 0 1280x800x24" \
  env LIBGL_ALWAYS_SOFTWARE=1 SDL_VIDEO_FORCE_EGL=1 ALSOFT_DRIVERS=null \
  elytra-cli launch --follow
```

Ctrl-C (or SIGTERM) is forwarded to elytra-core's cancel path, which terminates
the game cleanly — no orphan processes.

## Testing

Unit/lint gates:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --bins
```

End-to-end tests drive the real binary: they install Minecraft, exercise
accounts / Java / repair / backup / versions, and (optionally) **launch the game
for real** and wait for the sound engine to start before cancelling cleanly:

```sh
ELYTRA_E2E=1 cargo test --test e2e -- --nocapture --test-threads=1
# with a real launch (unix + X display):
ELYTRA_E2E=1 ELYTRA_E2E_LAUNCH=1 DISPLAY=:0 \
  cargo test --test e2e -- --nocapture --test-threads=1
```

| Env | Effect |
| --- | --- |
| `ELYTRA_E2E=1` | enable the suite (otherwise skipped) |
| `ELYTRA_E2E_LAUNCH=1` | also launch the game for real (unix only) |
| `ELYTRA_E2E_VERSION` | pin the version to install (default: latest release) |
| `ELYTRA_E2E_SOURCE` | `mirror` (default) / `official` / `auto` |
| `ELYTRA_E2E_SEED` | copy `versions/libraries/assets` from an existing `.minecraft` to speed things up |

CI runs the suite on all three platforms (real launch on Linux under Xvfb).

## License

GPL-3.0-only, same as [elytra-core](https://github.com/ElytraLauncher/elytra-core).
Not affiliated with Mojang or Microsoft.