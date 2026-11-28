use std::path::{Path, PathBuf};

use clap::Parser;
use indicatif::MultiProgress;

use crate::{modrinth, util::LauncherDirs};

#[derive(Parser, Debug)]
#[clap(name = "mc_cli", version = "0.0.1")]
pub struct App {
    #[clap(subcommand)]
    pub command: Subcommand,
}

#[derive(clap::Subcommand, Debug)]
pub enum Subcommand {
    Vanilla {
        version: Option<String>,

        #[clap(short, long, default_value = "10G")]
        mem: String,

        #[clap(short, long, default_value = "Player")]
        username: String,
    },
	Javaagent {
        version: Option<String>,

        #[clap(short, long, default_value = "10G")]
        mem: String,

        #[clap(short, long, default_value = "Player")]
        username: String,
	},
    Fabric {
        version: Option<String>,

        #[clap(short, long)]
        loader_version: Option<String>,

        #[clap(short, long, default_value = "10G")]
        mem: String,

        #[clap(short, long, default_value = "Player")]
        username: String,
    },
	Labric {
		version: Option<String>,

		#[clap(short, long)]
		loader_version: Option<String>,

		#[clap(short, long, default_value = "10G")]
		mem: String,

		#[clap(short, long, default_value = "Player")]
		username: String,
	},
	Babric {
		#[clap(short, long)]
		loader_version: Option<String>,

		#[clap(short, long, default_value = "10G")]
		mem: String,

		#[clap(short, long, default_value = "Player")]
		username: String,
	},
	Ornithe {
		version: Option<String>,

		#[clap(short, long)]
		loader_version: Option<String>,

		#[clap(short, long, default_value = "10G")]
		mem: String,

		#[clap(short, long, default_value = "Player")]
		username: String,
	},
    Quilt {
        version: Option<String>,

        #[clap(short, long)]
        loader_version: Option<String>,

        #[clap(short, long, default_value = "10G")]
        mem: String,

        #[clap(short, long, default_value = "false")]
        use_release: bool,

        #[clap(short, long, default_value = "Player")]
        username: String,
    },
    Liteloader {
        version: Option<String>,

        #[clap(short, long)]
        loader_version: Option<String>,

        #[clap(short, long, default_value = "10G")]
        mem: String,

        #[clap(short, long, default_value = "Player")]
        username: String,
    },
    Rift {
		version: Option<String>,

		#[clap(short, long)]
        loader_version: Option<String>,

        #[clap(short, long, default_value = "10G")]
        mem: String,

        #[clap(short, long, default_value = "Player")]
        username: String,
    },
	Risugami {
		version: Option<String>,

        #[clap(short, long, default_value = "10G")]
        mem: String,

        #[clap(short, long, default_value = "Player")]
        username: String,
	},
	#[command(about = "Install a modpack from an .mrpack")]
	Install {
		mrpack: PathBuf
	},
	#[command(about = "Modrinth integration")]
	#[clap(aliases = &["mr", "m"])]
	Modrinth {
		#[command(subcommand)]
		cmd: modrinth::cli::ModrinthKindCmd,
	},
    #[command(about = "List versions")]
	#[clap(aliases = &["v"])]
    Versions,
    #[command(about = "Open directories or files with the preferred application")]
	#[clap(aliases = &["o", "op"])]
    Open {
        #[command(subcommand)]
        target: OpenTarget,
    },
}

#[derive(clap::Subcommand, Debug)]
pub enum OpenTarget {
    #[command(about = "Opens the game directory")]
    Game,
    #[command(about = "Opens the mods directory")]
	#[clap(alias = "mod")]
    Mods,
    #[command(about = "Opens the resource packs directory")]
	#[clap(alias = "rp")]
    ResourcePacks,
    #[command(about = "Opens the logs directory")]
	#[clap(alias = "log")]
    Logs,
    #[command(about = "Opens the saves directory")]
	#[clap(aliases = &["worlds", "levels"])]
    Saves,
    #[command(about = "Opens the downloads directory")]
    Downloads,
    #[command(about = "Opens the data directory")]
    Data,
    #[command(about = "Opens the config directory")]
	#[clap(alias = "conf")]
    Config,
	#[command(about = "Opens the shader directory")]
	#[clap(alias = "shaders")]
	Shader,
    #[command(about = "Opens options.txt")]
    McOptions,
}

#[derive(Debug, Clone)]
pub struct McCtx<'a> {
	pub dirs: LauncherDirs,
	pub mp: &'a MultiProgress,
	pub opt_version: Option<String>,
	pub opt_loader_version: Option<String>,
	pub limit: String,
	pub version_dir: Option<&'a Path>,
	pub username: String,
	pub javaagent: bool,
}

#[derive(Debug, Clone)]
pub struct McLaunchCtx {
	pub dirs: LauncherDirs,
	pub limit: String,
	pub username: String,
	pub javaagent: bool,
	pub extra_game_args: Vec<String>,
	pub extra_classpath: Vec<PathBuf>,
	pub launchwrapper: bool
}

impl<'a> McCtx<'a> {
	pub fn into_launch_pro(self, extra_game_args: Vec<String>, extra_classpath: Vec<PathBuf>, launchwrapper: bool) -> McLaunchCtx {
		McLaunchCtx {
			dirs: self.dirs,
			limit: self.limit,
			username: self.username,
			javaagent: self.javaagent,
			extra_game_args,
			extra_classpath,
			launchwrapper,
		}
	}

	pub fn into_launch(self, extra_game_args: Vec<String>, launchwrapper: bool) -> McLaunchCtx {
		McLaunchCtx {
			dirs: self.dirs,
			limit: self.limit,
			username: self.username,
			javaagent: self.javaagent,
			extra_game_args,
			extra_classpath: vec![],
			launchwrapper,
		}
	}
}

pub trait McLoader<'a> {
	async fn install(&mut self, ctx: McCtx<'a>);

	fn launch(&self, ctx: McLaunchCtx);

	fn game_versions() -> String;

	fn loader_versions() -> String {
		"".to_string()
	}

	fn intermediary_versions() -> String {
		"".to_string()
	}

	fn maven() -> String {
		"".to_string()
	}

	fn id() -> String;
}

