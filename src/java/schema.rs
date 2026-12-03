use std::{collections::{BTreeMap, HashMap}, fmt::Display};

use color_print::{ceprintln, cprintln};
use indicatif::MultiProgress;
use serde::Deserialize;

use crate::{conf, util::LauncherDirs};

pub const JAVA_RUNTIME_INDEX_URL: &str = "https://piston-meta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "kebab-case")]
pub struct VanillaAllJavaVersions {
	pub linux: VanillaPlatformJavaVersions,
	pub linux_i386: VanillaPlatformJavaVersions,
	pub mac_os: VanillaPlatformJavaVersions,
	pub mac_os_arm64: VanillaPlatformJavaVersions,
	pub windows_arm64: VanillaPlatformJavaVersions,
	pub windows_x64: VanillaPlatformJavaVersions,
	pub windows_x86: VanillaPlatformJavaVersions,
}

impl VanillaAllJavaVersions {
	pub fn platform(&self) -> Option<&VanillaPlatformJavaVersions> {
		match (std::env::consts::OS, std::env::consts::ARCH) {
			("linux", "x86_64") => Some(&self.linux),
			("linux", "x86") => Some(&self.linux_i386),
			("macos", "x86_64") => Some(&self.mac_os),
			("macos", "aarch64") => Some(&self.mac_os_arm64),
			("windows", "x86_64") => Some(&self.windows_x64),
			("windows", "x86") => Some(&self.windows_x86),
			("windows", "aarch64") => Some(&self.windows_arm64),
			_ => None,
		}
	}
}

#[derive(Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "kebab-case")]
pub struct VanillaPlatformJavaVersions {
	pub java_runtime_alpha: Vec<VanillaJavaVersion>,
	pub java_runtime_beta: Vec<VanillaJavaVersion>,
	pub java_runtime_delta: Vec<VanillaJavaVersion>,
	pub java_runtime_epsilon: Vec<VanillaJavaVersion>,
	pub java_runtime_gamma: Vec<VanillaJavaVersion>,
	pub java_runtime_gamma_snapshot: Vec<VanillaJavaVersion>,
	pub jre_legacy: Vec<VanillaJavaVersion>,
	pub minecraft_java_exe: Vec<VanillaJavaVersion>,
}

#[derive(clap::Args, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct JavaVersion {
	pub component: JavaComponent,
	pub major_version: u32,
}

#[derive(clap::ValueEnum, Deserialize, Debug, Clone)]
#[serde(rename_all = "kebab-case")]
pub enum JavaComponent {
    JavaRuntimeAlpha,
    JavaRuntimeBeta,
    JavaRuntimeDelta,
    JavaRuntimeEpsilon,
    JavaRuntimeGamma,
    JavaRuntimeGammaSnapshot,
    JreLegacy,
    MinecraftJavaExe
}

impl Display for JavaComponent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JavaComponent::JavaRuntimeAlpha => write!(f, "java-runtime-alpha"),
            JavaComponent::JavaRuntimeBeta => write!(f, "java-runtime-beta"),
            JavaComponent::JavaRuntimeDelta => write!(f, "java-runtime-delta"),
            JavaComponent::JavaRuntimeEpsilon => write!(f, "java-runtime-epsilon"),
            JavaComponent::JavaRuntimeGamma => write!(f, "java-runtime-gamma"),
            JavaComponent::JavaRuntimeGammaSnapshot => write!(f, "java-runtime-gamma-snapshot"),
            JavaComponent::JreLegacy => write!(f, "jre-legacy"),
            JavaComponent::MinecraftJavaExe => write!(f, "minecraft-java-exe"),
        }
    }
}

impl Display for JavaVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}-{}", self.component, self.major_version)
    }
}

impl VanillaPlatformJavaVersions {
	pub fn get(&self, version: &JavaVersion) -> Option<&VanillaJavaVersion> {
		let versions = match version.component.to_string().as_str() {
			"java-runtime-alpha" => &self.java_runtime_alpha,
			"java-runtime-beta" => &self.java_runtime_beta,
			"java-runtime-delta" => &self.java_runtime_delta,
			"java-runtime-epsilon" => &self.java_runtime_epsilon,
			"java-runtime-gamma" => &self.java_runtime_gamma,
			"java-runtime-gamma-snapshot" => &self.java_runtime_gamma_snapshot,
			"jre-legacy" => &self.jre_legacy,
			"minecraft-java-exe" => &self.minecraft_java_exe,
			_ => return None,
		};

		versions.iter().find(|x| {
			x.version
				.name
				.starts_with(&version.major_version.to_string())
		})
	}

    pub fn all(self) -> BTreeMap<String, Vec<VanillaJavaVersion>> {
        let mut tree = BTreeMap::new();

        tree.insert("java-runtime-alpha".to_string(), self.java_runtime_alpha);
        tree.insert("java-runtime-beta".to_string(), self.java_runtime_beta);
        tree.insert("java-runtime-delta".to_string(), self.java_runtime_delta);
        tree.insert("java-runtime-epsilon".to_string(), self.java_runtime_epsilon);
        tree.insert("java-runtime-gamma".to_string(), self.java_runtime_gamma);
        tree.insert("java-runtime-gamma-snapshot".to_string(), self.java_runtime_gamma_snapshot);
        tree.insert("jre-legacy".to_string(), self.jre_legacy);
        tree.insert("minecraft-java-exe".to_string(), self.minecraft_java_exe);

        tree
    }
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "kebab-case")]
pub struct VanillaJavaVersion {
	pub manifest: VanillaJavaVersionManifest,
	pub version: VanillaJavaVersionVersion,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "kebab-case")]
pub struct VanillaJavaVersionVersion {
	pub name: String,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ActualVanillaJavaVersionManifest {
	pub files: HashMap<String, VanillaJavaVersionEntry>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum VanillaJavaVersionEntry {
	File {
		downloads: VanillaJavaVersionEntryDownloads,
		executable: bool,
	},

	Link {
		target: String,
	},

	#[serde(rename = "directory")]
	Dir,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct VanillaJavaVersionEntryDownloads {
	pub raw: VanillaJavaVersionDownload,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct VanillaJavaVersionDownload {
	pub sha1: String,
	pub url: String,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "kebab-case")]
pub struct VanillaJavaVersionManifest {
	pub sha1: String,
	pub url: String,
}

#[derive(clap::Subcommand, Debug)]
pub enum JavaCommand {
    #[clap(alias = "i")]
	Install(JavaVersion),

    #[clap(alias = "u")]
	Uninstall(JavaVersion),

    #[clap(aliases = &["l", "ls"])]
	List,

    #[clap(alias = "a")]
	All {
        component: Option<JavaComponent>
    },
}

impl JavaCommand {
	pub async fn run(&self, mp: MultiProgress, conf: &conf::Conf, dirs: &LauncherDirs) {
		match self {
			JavaCommand::Install(version) => {
				match super::fetch_java(conf.clone(), &mp, dirs, version).await {
					Some(path) => {
						cprintln!(
							"<g>installed {} at {}</>",
							version.to_string(),
							path.to_string_lossy()
						);
					}
					None => {
						ceprintln!("<r>failed to install {}</>", version.to_string());
					}
				};
			}
			JavaCommand::Uninstall(version) => {
				super::remove_java(dirs, version).await;
			}
			JavaCommand::List => {
				super::list_java(dirs).await;
			}
			JavaCommand::All { component }=> {
				super::all_java(&mp, component).await;
			}
		}
	}
}
