use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

const EXAMPLES: &str = "\
Examples:
  elytra-cli install                  Install the latest release
  elytra-cli install 1.21.4           Install a specific version
  elytra-cli launch                   Launch the default instance
  elytra-cli launch 26.3 --follow     Launch and stream game output
  elytra-cli account add-offline Steve
  elytra-cli java list                Show detected Java runtimes
  elytra-cli doctor                   Diagnose the environment
";

#[derive(Parser)]
#[command(
    name = "elytra-cli",
    version,
    about = "Colorful cross-platform Minecraft launcher powered by elytra-core",
    after_help = EXAMPLES
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,

    /// Override the game directory
    #[arg(long, global = true, env = "ELYTRA_GAME_DIR")]
    pub game_dir: Option<PathBuf>,

    /// Disable colored output
    #[arg(long, global = true)]
    pub no_color: bool,

    /// Download source preference
    #[arg(long, global = true, value_enum)]
    pub source: Option<SourceArg>,
}

#[derive(Clone, Copy, ValueEnum)]
pub enum SourceArg {
    Auto,
    Mirror,
    Official,
}

#[derive(Subcommand)]
pub enum Command {
    /// Install a Minecraft version (defaults to the latest release)
    #[command(alias = "i")]
    Install {
        /// Version id, e.g. 1.21.4; omit for latest release
        version: Option<String>,
        /// Instance directory name (defaults to the version id)
        #[arg(long)]
        name: Option<String>,
    },
    /// Launch the game
    #[command(alias = "play", alias = "run")]
    Launch {
        /// Instance name (defaults to the only/last installed instance)
        name: Option<String>,
        /// Account name to play with
        #[arg(long)]
        account: Option<String>,
        /// Max memory in MiB
        #[arg(long)]
        memory: Option<u32>,
        /// Java executable or home directory
        #[arg(long)]
        java: Option<PathBuf>,
        /// Game window width
        #[arg(long)]
        width: Option<u32>,
        /// Game window height
        #[arg(long)]
        height: Option<u32>,
        /// Stay attached and stream game output until exit
        #[arg(long)]
        follow: bool,
        /// Print the launch command without running it
        #[arg(long)]
        dry_run: bool,
    },
    /// List installed instances
    #[command(alias = "ls")]
    List,
    /// List remote Minecraft versions
    Versions {
        /// Include snapshots and old builds
        #[arg(long)]
        all: bool,
        /// Filter by substring
        #[arg(long)]
        search: Option<String>,
    },
    /// Manage player accounts
    Account {
        #[command(subcommand)]
        action: AccountAction,
    },
    /// Manage Java runtimes
    Java {
        #[command(subcommand)]
        action: JavaAction,
    },
    /// Verify and repair instance files
    Repair {
        /// Instance name (defaults to the only/last installed instance)
        name: Option<String>,
    },
    /// Back up instance saves
    Backup {
        /// Instance name (defaults to the only/last installed instance)
        name: Option<String>,
    },
    /// Diagnose environment: Java, directories, network
    Doctor,
}

#[derive(Subcommand)]
pub enum AccountAction {
    /// Add an offline account
    AddOffline {
        /// Player name
        name: String,
    },
    /// Log in to a third-party (Yggdrasil) server
    AddExternal {
        /// Auth server URL, e.g. https://littleskin.cn/api/yggdrasil
        #[arg(long)]
        server: String,
        /// Account email / username
        #[arg(long)]
        user: String,
    },
    /// Log in with a Microsoft account (opens browser)
    LoginMicrosoft,
    /// List saved accounts
    List,
    /// Set the default account
    Use {
        /// Account name
        name: String,
    },
    /// Remove a saved account
    Remove {
        /// Account name
        name: String,
    },
}

#[derive(Subcommand)]
pub enum JavaAction {
    /// Scan and list installed Java runtimes
    List,
    /// Pin a Java executable or home directory
    Use {
        /// Path to java executable or JAVA_HOME
        path: PathBuf,
    },
}
