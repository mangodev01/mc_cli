use std::path::PathBuf;

use serde::Deserialize;

use crate::{app::McLoader, babric::schema::Babric, labric::schema::Labric, ornithe::schema::Ornithe};

pub struct Fabric {
	pub ver_dir: Option<PathBuf>,
	pub main_class: String,
	pub java_exec: String,
}

impl Default for Fabric {
	fn default() -> Self {
		Self {
			ver_dir: None,
			main_class: "".to_string(),
			java_exec: "java".to_string(),
		}
	}
}

#[derive(Deserialize, Debug, Clone)]
pub struct FabricVersion {
	pub version: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct FabricLoaderVersion {
	pub separator: String,
	pub build: i32,
	pub maven: String,
	pub version: String,
}

impl FabricLoaderVersion {
	pub fn replace(&self) -> String {
		format!(
			"{}{}",
			self.maven
				.replace(&self.version, "")
				.replace(self.separator.as_str(), "/")
				.replace(".", "/")
				.replace(":", "/"),
			self.version
		)
	}
	pub fn jar_path(&self, loader: &'static str) -> String {
		if loader == Labric::id() || loader == Babric::id() || loader == Ornithe::id() {
			// use same loader jar for legacy fabric, babric and ornithe
			format!("{}/fabric-loader-{}.jar", self.replace(), self.version)
		} else {
			format!("{}/{}-loader-{}.jar", self.replace(), loader, self.version)
		}
	}
	pub fn json_path(&self, loader: &'static str) -> String {
		if loader == Labric::id() || loader == Babric::id() || loader == Ornithe::id() {
			// use same loader json for legacy fabric, babric and ornithe
			format!("{}/fabric-loader-{}.json", self.replace(), self.version)
		} else {
			format!("{}/{}-loader-{}.json", self.replace(), loader, self.version)
		}
	}
}

#[derive(Deserialize, Debug, Clone)]
pub struct FabricLib {
	pub name: String,
	pub url: String,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct FabricLoaderJson {
	pub libraries: FabricLibraries,
	pub main_class: FabricMainClass,
}

#[derive(Deserialize, Debug, Clone)]
pub struct FabricLibraries {
	pub client: Vec<FabricLib>,
	pub common: Vec<FabricLib>,
	//pub server: Vec<FabricLib>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct FabricMainClass {
	pub client: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct FabricIntermediaryVersion {
	pub maven: String,
	pub version: String,
}
