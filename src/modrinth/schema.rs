use std::borrow::Cow;

use clap::ValueEnum;
use serde::{Deserialize, Serialize};

pub const SEARCH_ENDPOINT: &str = "https://api.modrinth.com/v2/search";
pub const GET_ENDPOINT: &str = "https://api.modrinth.com/v2/project/";

pub fn get_version_url(slug: String, version: &String) -> String {
	format!(
		"https://api.modrinth.com/v2/project/{}/version/{}",
		slug, version
	)
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct GottenProject {
	/// slug of project
	pub slug: Option<String>,

	/// project type (mod / modpack / resourcepack / shader)
	pub project_type: Option<String>,

	/// title of project
	pub title: Option<String>,

	/// project description
	pub description: String,

	/// categories
	#[serde(default)]
	pub categories: Vec<String>,

	/// whether or not it needs to be installed on client-side (deprecated)
	pub client_side: Option<String>,

	/// whether or not it needs to be installed on server-side (deprecated)
	pub server_side: Option<String>,

	/// project body
	pub body: Option<String>,

	/// status (approved | archived | etc.)
	pub status: Option<String>,

	/// requested status (approved | archived | etc.)
	pub requested_status: Option<String>,

	#[serde(default)]
	pub additional_categories: Vec<String>,

	/// mc versions it supports
	pub game_versions: Vec<String>,

	/// icon url
	pub icon_url: Option<String>,

	/// issues url
	pub issues_url: Option<String>,

	/// source url
	pub source_url: Option<String>,

	/// wiki url
	pub wiki_url: Option<String>,

	/// discord url
	pub discord_url: Option<String>,

	/// donation url(s)
	pub donation_urls: Vec<DonationUrl>,

	/// gallery of images
	pub gallery: Vec<ImageRepr>,

	/// color of the project, automatically generated
	pub color: Option<i32>,

	/// moderation thread id
	pub thread_id: String,

	/// monetization status (monetized / demonetized / force-demonetized)
	pub monetization_status: String,

	/// project id
	pub id: String,

	/// project team
	pub team: String,

	/// body url
	pub body_url: Option<String>,

	/// a message a moderator sent regarding the project
	pub moderator_message: Option<ModeratorMessage>,

	/// iso-8601 date
	pub published: String,

	/// iso-8601 date
	pub updated: String,

	/// iso-8601 date
	pub approved: Option<String>,

	pub queued: Option<String>,

	pub followers: i32,

	pub license: License,

	/// a list of version ids
	pub versions: Vec<String>,

	/// a list of mod loaders supported by this project
	pub loaders: Vec<String>,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
#[serde(untagged)]
pub enum ImageRepr {
	Short(String),
	Full {
		url: String,
		raw_url: String,
		featured: bool,
		title: Option<String>,
		description: Option<String>,
		created: String,
		modified: Option<String>,
		ordering: Option<i32>,
	},
}

impl ImageRepr {
	pub fn get_url(&self) -> String {
		match self {
			ImageRepr::Short(url) => url.clone(),
			ImageRepr::Full {
				url,
				raw_url,
				featured,
				title,
				description,
				created,
				modified,
				ordering,
			} => url.clone(),
		}
	}
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct DonationUrl {
	pub id: String,
	pub platform: String,
	pub url: String,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Project {
	/// slug of project
	pub slug: String,

	/// project type (mod / modpack / resourcepack / shader)
	pub project_type: String,

	/// title of project
	pub title: String,

	/// project description
	pub description: String,

	/// categories
	pub categories: Vec<String>,

	/// whether or not it needs to be installed on client-side
	pub client_side: String,

	/// whether or not it needs to be installed on server-side
	pub server_side: String,

	/// project body
	pub body: Option<String>,

	/// status (approved | archived | etc.)
	pub status: Option<String>,

	/// requested status (approved | archived | etc.)
	pub requested_status: Option<String>,

	#[serde(default)]
	pub additional_categories: Vec<String>,

	/// mc versions it supports
	pub versions: Vec<String>,

	/// icon url
	pub icon_url: Option<String>,

	/// issues url
	pub issues_url: Option<String>,

	/// source url
	pub source_url: Option<String>,

	/// wiki url
	pub wiki_url: Option<String>,

	/// discord url
	pub discord_url: Option<String>,

	/// gallery of images
	pub gallery: Vec<String>,

	/// color of the project, automatically generated
	pub color: Option<i32>,

	/// project team
	pub author: String,

	/// body url
	pub body_url: Option<String>,

	/// a message a moderator sent regarding the project
	pub moderator_message: Option<ModeratorMessage>,

	/// iso-8601 date
	pub date_created: String,

	/// iso-8601 date
	pub date_modified: String,

	pub queued: Option<String>,

	pub follows: i32,

	pub license: License,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct ModeratorMessage {
	/// the message that a moderator has left for the project
	pub message: String,

	/// body of moderator message that the moderator has left for the project
	pub body: Option<String>,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
#[serde(from = "LicenseRepr")]
pub struct License {
	pub id: String,
	pub name: String,
	pub url: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum LicenseRepr {
	Id(String),
	Full {
		id: String,
		name: String,
		url: Option<String>,
	},
}

impl From<LicenseRepr> for License {
	fn from(repr: LicenseRepr) -> Self {
		match repr {
			LicenseRepr::Id(id) => Self {
				id,
				name: "".to_string(),
				url: None,
			},
			LicenseRepr::Full { id, name, url } => Self { id, name, url },
		}
	}
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Version {
	/// name of the version
	pub name: String,

	/// version number (eg 1.0.0)
	pub version_number: String,

	/// changelog of said version
	pub changelog: Option<String>,

	/// dependencies of said version
	pub dependencies: Vec<Dependency>,

	/// list of game versions it supports
	pub game_versions: Vec<String>,

	/// version type (release | beta | alpha)
	pub version_type: String,

	/// mod loaders it supports
	pub loaders: Vec<String>,

	pub featured: bool,

	/// version of status (listed | archived | draft | unlisted | scheduled | unknown)
	pub status: String,

	pub requested_status: Option<String>,

	/// id of version
	pub id: String,

	/// id of project
	pub project_id: Option<String>,

	/// id of author
	pub author_id: String,

	/// iso-8601 published date
	pub date_published: String,

	/// download number
	pub downloads: u32,

	pub changelog_url: Option<String>,

	/// a list of files available for download for this version
	pub files: Vec<File>,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct File {
	/// the filehashes
	pub hashes: Hashes,

	/// direct download link
	pub url: String,

	/// filename
	pub filename: String,

	/// whether this file is the primary one for its version
	pub primary: bool,

	/// size of file in bytes
	pub size: u32,

	/// required-resource-pack | optional-resource-pack | sources-jar | dev-jar | javadoc-jar | unknown | signature
	pub file_type: Option<String>,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Hashes {
	pub sha512: String,
	pub sha1: String,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Dependency {
	pub version_id: Option<String>,
	pub project_id: Option<String>,
	pub file_name: Option<String>,
	pub dependency_type: String,
}

#[derive(Serialize, Debug, Clone)]
pub struct ModrinthSearchRequest {
	pub query: String,

	pub facets: Vec<Vec<String>>,

	pub index: ModrinthSearchIndex,

	pub offset: i32,

	pub limit: i32,
}

impl ModrinthSearchRequest {
	pub fn queries(&self) -> Vec<(&str, Cow<'_, str>)> {
		let index_json = self
			.index
			.to_possible_value()
			.unwrap()
			.get_name()
			.to_string();
		let facets_json = serde_json::to_string(&self.facets).unwrap();
		let offset = self.offset.to_string();
		let limit = self.limit.to_string();

		vec![
			("query", Cow::Borrowed(&self.query)),
			("facets", Cow::Owned(facets_json)),
			("index", Cow::Owned(index_json)),
			("offset", Cow::Owned(offset)),
			("limit", Cow::Owned(limit)),
		]
	}
}

#[derive(Serialize, Debug, Clone)]
pub struct ModrinthGetRequest {
	pub slug: String,
}

impl ModrinthGetRequest {
	pub fn queries(&self) -> Vec<(&str, &str)> {
		vec![("slug", &self.slug)]
	}
}

#[derive(Serialize, Debug, Clone, clap::ValueEnum, Default)]
#[serde(rename_all = "snake_case")]
pub enum ModrinthSearchIndex {
	#[default]
	Relevance,

	Downloads,

	Follows,

	Newest,

	Updated,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ModrinthSearchResponse {
	pub hits: Vec<Project>,
	pub offset: i32,
	pub limit: u32,
	pub total_hits: u32,
}

#[derive(Deserialize, Serialize, Debug, Clone, clap::ValueEnum)]
pub enum ModrinthProjectType {
	#[serde(rename = "mod")]
	#[value(name = "mod")]
	Mod,

	#[serde(rename = "resourcepack")]
	#[value(name = "resourcepack")]
	ResourcePack,

	#[serde(rename = "datapack")]
	#[value(name = "datapack")]
	DataPack,

	#[serde(rename = "shader")]
	#[value(name = "shader")]
	Shader,

	#[serde(rename = "modpack")]
	#[value(name = "modpack")]
	Modpack,
	// no plugins or servers - we can't install those on the client (duh)
}
