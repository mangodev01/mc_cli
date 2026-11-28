use std::collections::HashMap;

use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct McArchiveModVersion {
	pub files: Vec<McArchiveModFile>,
	pub name: String,
}

#[derive(Deserialize, Debug)]
pub struct McArchiveModFile {
	pub sha256: String,
	pub name: String,
	pub archive_url: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct McArchiveMod {
	pub mod_versions: Vec<McArchiveModVersion>,
}

pub fn maven_to_path(coords: String) -> String {
	let parts: Vec<&str> = coords.split(':').collect();

	if parts.len() != 3 {
		panic!("Invalid Maven coordinates, expected format 'groupId:artifactId:version'");
	}

	let group_id = parts[0];
	let artifact_id = parts[1];
	let version = parts[2];

	let group_path = group_id.replace('.', "/");

	format!(
		"{}/{}/{}/{}-{}.jar",
		group_path, artifact_id, version, artifact_id, version
	)
}

#[derive(Deserialize, Debug, Clone)]
pub struct LiteLoaderRepo {
	pub url: String,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LiteLoaderTweaks {
	pub libraries: Vec<LiteLoaderLibrary>,
	pub version: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct LiteLoaderLibrary {
	pub name: String,
	pub url: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct LiteLoaderSnapshots {
	pub libraries: Vec<LiteLoaderLibrary>,
	#[serde(rename = "com.mumfrey:liteloader")]
	pub liteloader: HashMap<String, LiteLoaderTweaks>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct LiteLoaderVersion {
	pub repo: LiteLoaderRepo,
	pub snapshots: Option<LiteLoaderSnapshots>,
	pub artefacts: Option<LiteLoaderArtifact>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LiteLoaderArtifacts {
	pub libraries: Vec<LiteLoaderLibrary>,
	pub file: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct LiteLoaderArtifact {
	#[serde(rename = "com.mumfrey:liteloader")]
	pub liteloader: HashMap<String, LiteLoaderArtifacts>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct LiteLoaderVersions {
	pub versions: HashMap<String, LiteLoaderVersion>,
}
