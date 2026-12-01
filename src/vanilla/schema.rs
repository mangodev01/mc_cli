use std::{collections::HashMap, path::PathBuf};

use serde::Deserialize;

pub(super) const JAVA_RUNTIME_INDEX_URL: &str = "https://piston-meta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";

#[derive(Deserialize, Debug, Clone)]
pub struct VanillaVersion {
	pub id: String,
	pub url: String,
}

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

#[derive(Deserialize, Debug, Clone)]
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

impl VanillaPlatformJavaVersions {
	pub fn get(&self, version: JavaVersion) -> Option<&VanillaJavaVersion> {
		let versions = match version.component.as_str() {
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

#[derive(Deserialize, Debug, Clone)]
pub struct VanillaLatest {
	pub release: String,
	pub snapshot: String,
}

#[derive(Deserialize, Debug, Clone)]
#[allow(dead_code)]
pub struct VanillaManifest {
	pub latest: VanillaLatest,
	pub versions: Vec<VanillaVersion>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)]
pub struct VanillaAssetIndex {
	pub id: String,
	pub sha1: String,
	pub size: i32,
	pub total_size: i32,
	pub url: String,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct JavaVersion {
	pub component: String,
	pub major_version: u32,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct VanillaVersionJson {
	pub arguments: Option<VanillaArguments>,
	pub minecraft_arguments: Option<String>,
	pub downloads: VanillaDownloads,
	pub java_version: JavaVersion,
	pub libraries: Vec<VanillaLibrary>,
	pub main_class: String,
	#[serde(rename = "type")]
	pub kind: String,
	pub asset_index: VanillaAssetIndex,
}

#[derive(Deserialize, Debug, Clone)]
pub struct VanillaArguments {
	pub game: Vec<VanillaGameArgument>,
	pub jvm: Vec<VanillaJvmArgument>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "kebab-case")]
pub struct VanillaLibraryClassifiers {
	pub natives_windows_64: Option<VanillaLibraryDownload>,
	pub natives_windows_32: Option<VanillaLibraryDownload>,
	pub natives_windows: Option<VanillaLibraryDownload>,
	pub natives_osx: Option<VanillaLibraryDownload>,
	pub natives_osx_64: Option<VanillaLibraryDownload>,
	pub natives_osx_32: Option<VanillaLibraryDownload>,
	pub natives_linux: Option<VanillaLibraryDownload>,
	pub natives_linux_32: Option<VanillaLibraryDownload>,
	pub natives_linux_64: Option<VanillaLibraryDownload>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct VanillaLibraryDownloads {
	pub artifact: Option<VanillaLibraryDownload>,
	pub classifiers: Option<VanillaLibraryClassifiers>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct VanillaExtract {
	pub exclude: Vec<String>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct VanillaLibrary {
	pub downloads: VanillaLibraryDownloads,
	pub name: String,
	pub rules: Option<Vec<VanillaRule>>,
	pub extract: Option<VanillaExtract>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct VanillaDownload {
	pub sha1: String,
	pub url: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct VanillaLibraryDownload {
	pub path: String,
	pub sha1: String,
	pub url: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct VanillaDownloads {
	pub client: VanillaDownload,
}

#[derive(Deserialize, Debug, Clone)]
pub struct VanillaRuleFeatures(pub HashMap<String, bool>);

#[derive(Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum Os {
	Name { name: String },
	Arch { arch: String },
	Both { name: String, arch: String },
	// pub name: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct VanillaRule {
	pub action: String,
	pub features: Option<VanillaRuleFeatures>,
	pub os: Option<Os>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum VanillaGameArgumentValue {
	String(String),
	Strings(Vec<String>),
}

#[derive(Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum VanillaJvmArgumentValue {
	String(String),
	Strings(Vec<String>),
}

#[derive(Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum VanillaJvmArgument {
	String(String),
	ArgWithRule {
		rules: Vec<VanillaRule>,
		value: VanillaJvmArgumentValue,
	},
}

#[derive(Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum VanillaGameArgument {
	String(String),
	ArgWithRule {
		rules: Vec<VanillaRule>,
		value: VanillaGameArgumentValue,
	},
}

#[derive(Debug, Clone, Default)]
pub struct Vanilla {
	pub json: Option<VanillaVersionJson>,
	pub ver_dir: Option<PathBuf>,
	pub main_class: String,
	pub java_exec: String,
	pub retain_asm_all: bool,
}

pub fn matches_os_rule(rule: &VanillaRule) -> bool {
	let mut matches_rule: bool = false;
	let os = &rule.os;
	if os.is_none() {
		return true;
	}
	match os.clone().unwrap().clone() {
		Os::Name { name } => {
			let os = get_os();
			if name == os {
				matches_rule = true;
			}
		}
		Os::Arch { arch } => {
			let cur_arch = get_arch();
			if arch == cur_arch {
				matches_rule = true;
			}
		}
		Os::Both { name, arch } => {
			let cur_arch = get_arch();
			if arch == cur_arch {
				matches_rule = true;
			}
			let os = get_os();
			if name == os && matches_rule {
				matches_rule = true;
			}
		}
	}
	matches_rule && rule.action == "allow"
}

pub fn matches_arg_rule(features: HashMap<String, bool>, rule: &VanillaRule) -> bool {
	if rule.features.is_none() {
		return true;
	}
	let matches_rule: bool =
		hashmap_contains::<String, bool>(&features, &rule.features.clone().unwrap().0);
	matches_rule && rule.action == "allow"
}

pub fn classifiers_needed(classifiers: &VanillaLibraryClassifiers) -> Vec<&VanillaLibraryDownload> {
	let mut downloads = vec![];

	let arch = std::env::consts::ARCH;

	match std::env::consts::OS {
		"macos" => {
			if let Some(download) = &classifiers.natives_osx {
				downloads.push(download);
			}
			if let Some(download) = &classifiers.natives_osx_64 {
				downloads.push(download);
			}
			if let Some(download) = &classifiers.natives_osx_32 {
				downloads.push(download);
			}
		}
		"windows" => {
			if arch == "x86_64" {
				if let Some(download) = &classifiers.natives_windows_64 {
					downloads.push(download);
				}
			} else if arch == "x86"
				&& let Some(download) = &classifiers.natives_windows_32
			{
				downloads.push(download);
			}

			if let Some(download) = &classifiers.natives_windows {
				downloads.push(download);
			}
		}
		"linux" => {
			if arch == "x86_64" {
				if let Some(download) = &classifiers.natives_linux_64 {
					downloads.push(download);
				}
			} else if arch == "x86"
				&& let Some(download) = &classifiers.natives_linux_32
			{
				downloads.push(download);
			}

			if let Some(download) = &classifiers.natives_linux {
				downloads.push(download);
			}
		}
		_ => {}
	}

	downloads
}

pub fn hashmap_contains<K: Eq + std::hash::Hash, V: PartialEq>(
	big: &std::collections::HashMap<K, V>,
	small: &std::collections::HashMap<K, V>,
) -> bool {
	small.iter().all(|(k, v)| big.get(k) == Some(v))
}

pub fn get_os() -> &'static str {
	match std::env::consts::OS {
		"windows" => "windows",
		"macos" => "osx",
		"linux" => "linux",
		_ => "unknown", // fallback for weird platforms
	}
}

pub fn get_arch() -> &'static str {
	match std::env::consts::ARCH {
		"x86_64" => "x86_64",
		"x86" => "x86",
		"aarch64" => "aarch64",
		"arm" => "arm32",
		_ => "unknown",
	}
}

pub fn get_ver_json_url(manifest: VanillaManifest, version: String) -> String {
	let mut found = false;
	let mut url = "".to_owned();
	manifest.versions.iter().any(|item| {
		found = item.id.trim() == version.trim();
		if found {
			url = item.url.clone();
		}
		found
	});
	if !found {
		eprintln!("FATAL: The specified version does not exist.");
		std::process::exit(-1);
	};
	url
}
