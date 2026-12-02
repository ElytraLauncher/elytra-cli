# Elytra CLI

[![CI](https://github.com/ElytraLauncher/elytra-cli/actions/workflows/ci.yml/badge.svg)](https://github.com/ElytraLauncher/elytra-cli/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ElytraLauncher/elytra-cli)](https://github.com/ElytraLauncher/elytra-cli/releases)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-blue.svg)](LICENSE)

[English](README.md) | **简体中文**

基于 [elytra-core](https://github.com/ElytraLauncher/elytra-core)（Elytra
Launcher GUI 的同款引擎）打造的**跨平台命令行 Minecraft 启动器**。单个可执行
文件、无 GUI 依赖，在 **Windows / Linux / macOS** 的终端里完成安装、启动、修复
与备份。

```
elytra-cli install            # 下载最新正式版（镜像加速）
elytra-cli account add-offline Steve
elytra-cli launch --follow    # 开玩，实时游戏日志
```

## 特性

- 🌍 **跨平台** —— 提供 Linux (x86_64)、Windows (x86_64)、macOS（Apple Silicon
  与 Intel）预编译二进制，三平台命令完全一致。
- ⚡ **高速下载** —— elytra-core 多线程下载器，官方 / 镜像 / 自动源切换
  （`--source`）。
- 🔐 **三种登录方式** —— 离线账户、第三方皮肤站（LittleSkin、Ely.by 等）、
  微软正版登录（浏览器 PKCE 流程）。
- ☕ **Java 管理** —— 自动扫描 JDK、按版本做兼容性检查，也可用 `java use` /
  `launch --java` 指定运行时。
- 🩺 **自维护** —— `repair` 补齐缺失/损坏文件，`doctor` 体检环境，`backup`
  备份存档。
- 🖥️ **无头环境友好** —— `--dry-run` 打印完整 JVM 命令行；`--follow` 流式输出
  游戏日志，Ctrl-C/SIGTERM 会转发给 core 的取消逻辑，干净退出。

## 安装

### 预编译二进制

从 [最新 Release](https://github.com/ElytraLauncher/elytra-cli/releases/latest)
下载对应平台压缩包，解压后把 `elytra-cli`（Windows 为 `elytra-cli.exe`）加入
`PATH`。

| 平台 | 文件 |
| --- | --- |
| Linux x86_64 | `elytra-cli-linux-x86_64.tar.gz` |
| Windows x86_64 | `elytra-cli-windows-x86_64.zip` |
| macOS Apple Silicon | `elytra-cli-macos-aarch64.tar.gz` |
| macOS Intel | `elytra-cli-macos-x86_64.tar.gz` |

### 从源码构建

需要较新的 stable Rust（以 1.99 验证）与 C 工具链（elytra-core 使用原生
TLS/钥匙串绑定；Linux 上请安装 `clang`/`libclang` 与 `pkg-config`）：

```sh
cargo install --git https://github.com/ElytraLauncher/elytra-cli.git
# 或克隆后 cargo build --release
```

玩游戏需要 Java 运行时（视 Minecraft 版本而定：JDK 8/17/21/25）。
`elytra-cli doctor` 会告诉你缺什么。

### Nix / NixOS

启用 flakes 后：

```sh
nix run github:ElytraLauncher/elytra-cli               # 直接运行
nix profile install github:ElytraLauncher/elytra-cli   # 安装
```

包内已为 NixOS 打包游戏所需的 OpenGL/Vulkan/OpenAL/X11 动态库（wrapper 注入
`LD_LIBRARY_PATH`），并附带默认 JDK 25（仍可用 `java use` 覆盖）。`nix develop`
提供 Rust 工具链、`libclang` 与同样的运行时库，便于从源码构建。

## 快速上手

```sh
elytra-cli doctor                     # 检查 Java、网络、目录
elytra-cli install 1.21.4             # 省略版本号则安装最新正式版
elytra-cli account add-offline Steve  # 离线账户
elytra-cli launch --follow            # 启动并流式输出游戏日志
```

更多用法：

```sh
elytra-cli versions --search 1.21     # 浏览远程版本列表
elytra-cli list                       # 已安装实例
elytra-cli launch --memory 4096 --width 1280 --height 720
elytra-cli launch --dry-run           # 只打印 JVM 命令，不启动
elytra-cli repair                     # 修复上次实例的缺失文件
elytra-cli backup                     # 备份存档（保留 5 份）
elytra-cli java list                  # 已检测到的 JDK
elytra-cli java use /path/to/java     # 固定 Java 运行时
```

### 账户

```sh
elytra-cli account add-offline Steve                     # 离线账户
elytra-cli account add-external --server https://littleskin.cn/api/yggdrasil --user you@mail.com
elytra-cli account login-microsoft                       # 打开浏览器登录
elytra-cli account list                                  # ★ 标记默认账户
elytra-cli account use Steve
elytra-cli account remove Steve
```

`launch --account <名称>` 可临时覆盖默认账户；外置登录账户会在启动前自动刷新。

## 全局选项

| 参数 | 环境变量 | 说明 |
| --- | --- | --- |
| `--game-dir <目录>` | `ELYTRA_GAME_DIR` | Minecraft 目录（默认按系统数据目录） |
| `--source <auto\|mirror\|official>` | — | 下载源策略（默认 `auto`） |
| `--no-color` | `NO_COLOR` | 关闭色彩 |
| — | `ELYTRA_CONFIG_DIR` | 覆盖配置目录（测试用） |
| — | `ELYTRA_LOG` | core 日志级别（`error`/`warn`/`info`/`debug`） |

配置文件位置：Linux `~/.config/elytra-cli/config.toml`；Windows
`%APPDATA%\elytra-cli\config.toml`；macOS
`~/Library/Application Support/elytra-cli/config.toml`。

## 无头 / CI 环境

`--follow` 可用于 SSH 与 CI。无头 Linux 上提供 X 服务与软件渲染即可：

```sh
xvfb-run -a -s "-screen 0 1280x800x24" \
  env LIBGL_ALWAYS_SOFTWARE=1 SDL_VIDEO_FORCE_EGL=1 ALSOFT_DRIVERS=null \
  elytra-cli launch --follow
```

Ctrl-C（或 SIGTERM）会转发到 elytra-core 的取消路径，游戏被干净终止，不会留下
孤儿进程。

## 测试

格式 / lint / 单测门禁：

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --bins
```

端到端（e2e）测试驱动真实二进制：安装 Minecraft、覆盖账户 / Java / 修复 / 备份 /
版本列表等 core 功能，并可选**真实启动游戏**，等待声音引擎启动后再干净取消：

```sh
ELYTRA_E2E=1 cargo test --test e2e -- --nocapture --test-threads=1
# 含真实启动（unix + X 显示）：
ELYTRA_E2E=1 ELYTRA_E2E_LAUNCH=1 DISPLAY=:0 \
  cargo test --test e2e -- --nocapture --test-threads=1
```

| 环境变量 | 作用 |
| --- | --- |
| `ELYTRA_E2E=1` | 启用 e2e（否则跳过） |
| `ELYTRA_E2E_LAUNCH=1` | 额外真实启动游戏（仅 unix） |
| `ELYTRA_E2E_VERSION` | 指定安装版本（默认最新正式版） |
| `ELYTRA_E2E_SOURCE` | `mirror`（默认）/ `official` / `auto` |
| `ELYTRA_E2E_SEED` | 从已有 `.minecraft` 复制 `versions/libraries/assets` 加速测试 |

CI 在三平台运行该套件（Linux 在 Xvfb 下真实启动游戏）。

## 许可证

GPL-3.0-only，与 [elytra-core](https://github.com/ElytraLauncher/elytra-core)
一致。与 Mojang / Microsoft 无关联。