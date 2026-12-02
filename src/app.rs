use std::path::{Path, PathBuf};

use clap::Parser;
use indicatif::MultiProgress;

use crate::{conf, java, modrinth, util::LauncherDirs};

#[derive(Parser, Debug)]
#[clap(name = "mc_cli", version = env!("CARGO_PKG_VERSION"))]
pub struct App {
	#[clap(subcommand)]
	pub command: Subcommand,
}

#[derive(clap::Args, Debug, Clone)]
pub struct LaunchArgs {
	pub version: Option<String>,

	#[clap(short, long, default_value = "6G")]
	pub mem: String,

	#[clap(short, long, default_value = "Player")]
	pub username: String,
}

#[derive(clap::Args, Debug, Clone)]
pub struct JavaagentLaunchArgs {
	#[command(flatten)]
	pub launch: LaunchArgs,
}

#[derive(clap::Args, Debug, Clone)]
pub struct LoaderLaunchArgs {
	#[command(flatten)]
	pub launch: LaunchArgs,

	#[clap(short, long)]
	pub loader_version: Option<String>,
}

#[derive(clap::Args, Debug, Clone)]
pub struct AgentLoaderLaunchArgs {
	#[command(flatten)]
	pub launch: LoaderLaunchArgs,
}

pub(crate) trait IntoMcCtx<'a> {
	fn into_ctx(self, conf: conf::Conf, dirs: LauncherDirs, mp: &'a MultiProgress) -> McCtx<'a>;
}

impl<'a> IntoMcCtx<'a> for LaunchArgs {
	fn into_ctx(self, conf: conf::Conf, dirs: LauncherDirs, mp: &'a MultiProgress) -> McCtx<'a> {
		McCtx {
			conf,
			dirs,
			mp,
			opt_version: self.version,
			opt_loader_version: None,
			limit: self.mem,
			version_dir: None,
			username: self.username,
			javaagent: false,
		}
	}
}

impl<'a> IntoMcCtx<'a> for JavaagentLaunchArgs {
	fn into_ctx(self, conf: conf::Conf, dirs: LauncherDirs, mp: &'a MultiProgress) -> McCtx<'a> {
		McCtx {
			conf,
			dirs,
			mp,
			opt_version: self.launch.version,
			opt_loader_version: None,
			limit: self.launch.mem,
			version_dir: None,
			username: self.launch.username,
			javaagent: true,
		}
	}
}

impl<'a> IntoMcCtx<'a> for LoaderLaunchArgs {
	fn into_ctx(self, conf: conf::Conf, dirs: LauncherDirs, mp: &'a MultiProgress) -> McCtx<'a> {
		McCtx {
			conf,
			dirs,
			mp,
			opt_version: self.launch.version,
			opt_loader_version: self.loader_version,
			limit: self.launch.mem,
			version_dir: None,
			username: self.launch.username,
			javaagent: false,
		}
	}
}

impl<'a> IntoMcCtx<'a> for AgentLoaderLaunchArgs {
	fn into_ctx(self, conf: conf::Conf, dirs: LauncherDirs, mp: &'a MultiProgress) -> McCtx<'a> {
		McCtx {
			conf,
			dirs,
			mp,
			opt_version: self.launch.launch.version,
			opt_loader_version: self.launch.loader_version,
			limit: self.launch.launch.mem,
			version_dir: None,
			username: self.launch.launch.username,
			javaagent: true,
		}
	}
}

#[derive(clap::Subcommand, Debug)]
pub enum Subcommand {
	Vanilla(LaunchArgs),
	Javaagent(JavaagentLaunchArgs),
	Fabric(AgentLoaderLaunchArgs),
	Labric(AgentLoaderLaunchArgs),
	Babric(AgentLoaderLaunchArgs),
	Ornithe(AgentLoaderLaunchArgs),
	Quilt(AgentLoaderLaunchArgs),
	Liteloader(LoaderLaunchArgs),
	Rift(LoaderLaunchArgs),
	Risugami(LoaderLaunchArgs),

	#[command(about = "install a modpack from an .mrpack")]
	Install {
		mrpack: PathBuf,
	},
	#[command(about = "modrinth integration")]
	#[clap(aliases = &["mr", "m"])]
	Modrinth {
		#[command(subcommand)]
		cmd: modrinth::cli::ModrinthKindCmd,
	},
	#[command(about = "list versions")]
	#[clap(aliases = &["v"])]
	Versions,
	#[command(about = "open directories or files with the preferred application")]
	#[clap(aliases = &["o", "op"])]
	Open {
		#[command(subcommand)]
		target: OpenTarget,
	},

	#[command(about = "manage java installations")]
	Java {
		#[command(subcommand)]
		action: java::JavaCommand,
	},
}

#[derive(clap::Subcommand, Debug)]
pub enum OpenTarget {
	#[command(about = "opens the game directory")]
	Game,
	#[command(about = "opens the mods directory")]
	#[clap(alias = "mod")]
	Mods,
	#[command(about = "opens the resource packs directory")]
	#[clap(alias = "rp")]
	ResourcePacks,
	#[command(about = "opens the logs directory")]
	#[clap(alias = "log")]
	Logs,
	#[command(about = "opens the saves directory")]
	#[clap(aliases = &["worlds", "levels"])]
	Saves,
	#[command(about = "opens the downloads directory")]
	Downloads,
	#[command(about = "opens the data directory")]
	Data,
	#[command(about = "opens the config directory")]
	#[clap(alias = "conf")]
	Config,
	#[command(about = "opens the shader directory")]
	#[clap(alias = "shaders")]
	Shader,
	#[command(about = "opens the versions directory")]
	#[clap(alias = "vers")]
	Versions,
	#[command(about = "opens the java versions directory")]
	Java,
	#[command(about = "opens options.txt")]
	#[clap(aliases = &["options", "option", "opt", "opts"])]
	McOptions,
}

#[derive(Debug, Clone)]
pub struct McCtx<'a> {
	pub conf: conf::Conf,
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
	pub conf: conf::Conf,
	pub dirs: LauncherDirs,
	pub limit: String,
	pub username: String,
	pub javaagent: bool,
	pub extra_game_args: Vec<String>,
	pub extra_classpath: Vec<PathBuf>,
	pub launchwrapper: bool,
}

impl<'a> McCtx<'a> {
	pub fn into_launch(self, extra_game_args: Vec<String>, launchwrapper: bool) -> McLaunchCtx {
		McLaunchCtx {
			conf: self.conf,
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
