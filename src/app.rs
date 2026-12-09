use std::path::{Path, PathBuf};

use clap::{Parser, ValueHint};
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

	#[arg(short, long, default_value_t = false)]
	pub install_only: bool,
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
	fn ctx(
		&'a self,
		conf: &'static conf::Conf,
		dirs: &'static LauncherDirs,
		mp: &'a MultiProgress,
	) -> McCtx<'a>;
}

impl<'a> IntoMcCtx<'a> for LaunchArgs {
	fn ctx(
		&'a self,
		conf: &'static conf::Conf,
		dirs: &'static LauncherDirs,
		mp: &'a MultiProgress,
	) -> McCtx<'a> {
		McCtx {
			conf,
			dirs,
			mp,
			opt_version: self.version.as_deref(),
			opt_loader_version: None,
			limit: &self.mem,
			version_dir: None,
			username: &self.username,
			javaagent: false,
			install_only: self.install_only,
		}
	}
}

impl<'a> IntoMcCtx<'a> for JavaagentLaunchArgs {
	fn ctx(
		&'a self,
		conf: &'static conf::Conf,
		dirs: &'static LauncherDirs,
		mp: &'a MultiProgress,
	) -> McCtx<'a> {
		McCtx {
			conf,
			dirs,
			mp,
			opt_version: self.launch.version.as_deref(),
			opt_loader_version: None,
			limit: &self.launch.mem,
			version_dir: None,
			username: &self.launch.username,
			javaagent: true,
			install_only: self.launch.install_only,
		}
	}
}

impl<'a> IntoMcCtx<'a> for LoaderLaunchArgs {
	fn ctx(
		&'a self,
		conf: &'static conf::Conf,
		dirs: &'static LauncherDirs,
		mp: &'a MultiProgress,
	) -> McCtx<'a> {
		McCtx {
			conf,
			dirs,
			mp,
			opt_version: self.launch.version.as_deref(),
			opt_loader_version: self.loader_version.as_deref(),
			limit: &self.launch.mem,
			version_dir: None,
			username: &self.launch.username,
			javaagent: false,
			install_only: self.launch.install_only,
		}
	}
}

impl<'a> IntoMcCtx<'a> for AgentLoaderLaunchArgs {
	fn ctx(
		&'a self,
		conf: &'static conf::Conf,
		dirs: &'static LauncherDirs,
		mp: &'a MultiProgress,
	) -> McCtx<'a> {
		McCtx {
			conf,
			dirs,
			mp,
			opt_version: self.launch.launch.version.as_deref(),
			opt_loader_version: self.launch.loader_version.as_deref(),
			limit: &self.launch.launch.mem,
			version_dir: None,
			username: &self.launch.launch.username,
			javaagent: true,
			install_only: self.launch.launch.install_only,
		}
	}
}

#[derive(clap::Subcommand, Debug)]
pub enum Subcommand {
	#[command(next_help_heading = "launch minecraft")]
	#[command(about = "launch minecraft")]
	Vanilla(LaunchArgs),
	#[command(about = "launch minecraft with javaagents")]
	Javaagent(JavaagentLaunchArgs),
	#[command(about = "launch minecraft with fabric")]
	Fabric(AgentLoaderLaunchArgs),
	#[command(about = "launch minecraft with legacy fabric")]
	Labric(AgentLoaderLaunchArgs),
	#[command(about = "launch minecraft with babric")]
	Babric(AgentLoaderLaunchArgs),
	#[command(about = "launch minecraft with ornithe")]
	Ornithe(AgentLoaderLaunchArgs),
	#[command(about = "launch minecraft with quilt")]
	Quilt(AgentLoaderLaunchArgs),
	#[command(about = "launch minecraft with liteloader")]
	Liteloader(LoaderLaunchArgs),
	#[command(about = "launch minecraft with rift")]
	Rift(LoaderLaunchArgs),
	#[command(about = "launch minecraft with risugami")]
	Risugami(LoaderLaunchArgs),

	#[command(next_help_heading = "installation management")]
	#[command(about = "install a modpack from an .mrpack")]
	Install {
		#[arg(value_hint = ValueHint::FilePath)]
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

	#[command(next_help_heading = "util")]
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

	#[command(about = "generate a completion script")]
	#[clap(aliases = &["completions", "completion"])]
	Complete {
		shell: clap_complete::Shell
	},

	#[command(about = "generate a conf schema json")]
	Schema,
}

#[derive(clap::ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstanceLoader {
	Vanilla,
	Fabric,
	Labric,
	Babric,
	Ornithe,
	Quilt,
	Liteloader,
	Rift,
	Risugami,
}

impl InstanceLoader {
	pub fn dir_prefix(self) -> Option<&'static str> {
		match self {
			Self::Vanilla => None,
			Self::Fabric => Some("fabric"),
			Self::Labric => Some("labric"),
			Self::Babric => Some("babric"),
			Self::Ornithe => Some("ornithe"),
			Self::Quilt => Some("quilt"),
			Self::Liteloader => Some("liteloader"),
			Self::Rift => Some("rift"),
			Self::Risugami => Some("risugami"),
		}
	}

	pub fn version_dir_name(self, game_version: &str) -> String {
		match self.dir_prefix() {
			Some(prefix) => format!("{}-{}", prefix, game_version),
			None => game_version.to_string(),
		}
	}
}

#[derive(clap::ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModLoader {
	Fabric,
	Labric,
	Babric,
	Ornithe,
	Quilt,
	Liteloader,
	Rift,
	Risugami,
}

impl ModLoader {
	pub fn dir_prefix(self) -> &'static str {
		match self {
			Self::Fabric => "fabric",
			Self::Labric => "labric",
			Self::Babric => "babric",
			Self::Ornithe => "ornithe",
			Self::Quilt => "quilt",
			Self::Liteloader => "liteloader",
			Self::Rift => "rift",
			Self::Risugami => "risugami",
		}
	}

	pub fn version_dir_name(self, game_version: &str) -> String {
		format!("{}-{}", self.dir_prefix(), game_version)
	}
}

#[derive(clap::Args, Debug, Clone)]
pub struct InstanceArgs {
	#[clap(value_name = "LOADER")]
	pub loader: InstanceLoader,

	#[clap(value_name = "GAME_VERSION")]
	pub game_version: String,
}

impl InstanceArgs {
	pub fn version_dir_name(&self) -> String {
		self.loader.version_dir_name(&self.game_version)
	}
}

#[derive(clap::Args, Debug, Clone)]
pub struct ModArgs {
	#[clap(value_name = "LOADER")]
	pub loader: ModLoader,

	#[clap(value_name = "GAME_VERSION")]
	pub game_version: String,
}

impl ModArgs {
	pub fn version_dir_name(&self) -> String {
		self.loader.version_dir_name(&self.game_version)
	}
}

#[derive(clap::Subcommand, Debug)]
pub enum OpenTarget {
	#[command(about = "opens the game directory")]
	Game(InstanceArgs),
	#[command(about = "opens the mods directory")]
	#[clap(alias = "mod")]
	Mods(ModArgs),
	#[command(about = "opens the resource packs directory")]
	#[clap(alias = "rp")]
	ResourcePacks(InstanceArgs),
	#[command(about = "opens the logs directory")]
	#[clap(alias = "log")]
	Logs(InstanceArgs),
	#[command(about = "opens the saves directory")]
	#[clap(aliases = &["worlds", "levels"])]
	Saves(InstanceArgs),
	#[command(about = "opens the downloads directory")]
	Downloads(InstanceArgs),
	#[command(about = "opens the data directory")]
	Data(InstanceArgs),
	#[command(about = "opens the config directory")]
	#[clap(alias = "conf")]
	Config(InstanceArgs),
	#[command(about = "opens the shader directory")]
	#[clap(alias = "shaders")]
	Shader(InstanceArgs),
	#[command(about = "opens the versions directory")]
	#[clap(alias = "vers")]
	Versions,
	#[command(about = "opens the java versions directory")]
	Java,
	#[command(about = "opens options.txt")]
	#[clap(aliases = &["options", "option", "opt", "opts"])]
	McOptions(InstanceArgs),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenTargetKind {
	Game,
	Mods,
	ResourcePacks,
	Logs,
	Saves,
	Downloads,
	Data,
	Config,
	Shader,
	Versions,
	Java,
	McOptions,
}

impl OpenTarget {
	pub fn kind(&self) -> OpenTargetKind {
		match self {
			Self::Game(_) => OpenTargetKind::Game,
			Self::Mods(_) => OpenTargetKind::Mods,
			Self::ResourcePacks(_) => OpenTargetKind::ResourcePacks,
			Self::Logs(_) => OpenTargetKind::Logs,
			Self::Saves(_) => OpenTargetKind::Saves,
			Self::Downloads(_) => OpenTargetKind::Downloads,
			Self::Data(_) => OpenTargetKind::Data,
			Self::Config(_) => OpenTargetKind::Config,
			Self::Shader(_) => OpenTargetKind::Shader,
			Self::Versions => OpenTargetKind::Versions,
			Self::Java => OpenTargetKind::Java,
			Self::McOptions(_) => OpenTargetKind::McOptions,
		}
	}

	pub fn version_dir_name(&self) -> Option<String> {
		match self {
			Self::Game(args)
			| Self::ResourcePacks(args)
			| Self::Logs(args)
			| Self::Saves(args)
			| Self::Downloads(args)
			| Self::Data(args)
			| Self::Config(args)
			| Self::Shader(args)
			| Self::McOptions(args) => Some(args.version_dir_name()),
			Self::Mods(args) => Some(args.version_dir_name()),
			Self::Versions | Self::Java => None,
		}
	}
}

#[derive(Debug, Clone)]
pub struct McCtx<'a> {
	pub conf: &'static conf::Conf,
	pub dirs: &'static LauncherDirs,
	pub mp: &'a MultiProgress,
	pub opt_version: Option<&'a str>,
	pub opt_loader_version: Option<&'a str>,
	pub limit: &'a str,
	pub version_dir: Option<&'a Path>,
	pub username: &'a str,
	pub javaagent: bool,
	pub install_only: bool,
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
			conf: self.conf.clone(),
			dirs: self.dirs.clone(),
			limit: self.limit.to_string(),
			username: self.username.to_string(),
			javaagent: self.javaagent,
			extra_game_args,
			extra_classpath: vec![],
			launchwrapper,
		}
	}
}

pub trait McLoader<'a> {
	async fn install(&mut self, ctx: &'a McCtx<'a>);

	fn launch(&self, ctx: McLaunchCtx);

	fn game_versions() -> String;

	fn loader_versions() -> String {
		"".to_string()
	}

	fn intermediary_versions() -> String {
		"".to_string()
	}

	fn intermediary_maven() -> String {
		Self::maven()
	}

	fn maven() -> String {
		"".to_string()
	}

	fn id() -> String;
}
