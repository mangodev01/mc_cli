use std::{borrow::Cow, path::PathBuf, str::FromStr};

use clap::ValueEnum;
use color_print::cprintln;
use indicatif::MultiProgress;

use crate::util::LauncherDirs;

use futures_util::StreamExt;
use indicatif::{ProgressBar, ProgressStyle};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tokio::io::AsyncWriteExt;

const MODRINTH_SEARCH_ENDPOINT: &str = "https://api.modrinth.com/v2/search";
const MODRINTH_GET_ENDPOINT: &str = "https://api.modrinth.com/v2/project/";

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
	pub gallery: Vec<String>,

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
pub struct DonationUrl {
	pub id: String,
	pub platform: String,
	pub url: String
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
	pub body: Option<String>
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
    Full { id: String, name: String, url: Option<String> },
}

impl From<LicenseRepr> for License {
    fn from(repr: LicenseRepr) -> Self {
		match repr {
			LicenseRepr::Id(id) => Self { id, name: "".to_string(), url: None },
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
	pub project_id: String,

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
	pub project_id: String,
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
		let index_json = self.index.to_possible_value().unwrap().get_name().to_string();
		let facets_json = serde_json::to_string(&self.facets).unwrap();
		let offset = self.offset.to_string();
		let limit = self.limit.to_string();

		return vec![
			("query", Cow::Borrowed(&self.query)),
			("facets", Cow::Owned(facets_json)),
			("index", Cow::Owned(index_json)),
			("offset", Cow::Owned(offset)),
			("limit", Cow::Owned(limit))
		];
	}
}

#[derive(Serialize, Debug, Clone)]
pub struct ModrinthGetRequest {
	pub slug: String
}

impl ModrinthGetRequest {
	pub fn queries(&self) -> Vec<(&str, &str)> {
		return vec![
			("slug", &self.slug)
		];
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

	Updated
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


#[derive(clap::Args, Debug, Clone)]
pub struct ModrinthCmd {
	pub kind: ModrinthProjectType,

	#[command(subcommand)]
	pub action: ModrinthAction
}

#[derive(clap::Subcommand, Debug, Clone)]
pub enum ModrinthAction {
	Search {
		query: String,

		#[arg(short, long, default_value = "relevance")]
		index: ModrinthSearchIndex,

		#[arg(short, long, value_delimiter = ',')]
		version: Vec<VersionSpec>,

		#[arg(short, long, value_delimiter = ',')]
		category: Vec<String>,

		#[arg(short, long, value_delimiter = ',')]
		loader: Vec<ModLoader>,

		#[arg(short, long, value_delimiter = ',')]
		shader_loader: Vec<ShaderLoader>,
	},
	Install {
		slug: String,

		version: String,

		loader: Option<ModLoader>,

		shader_loader: Option<ShaderLoader>
	}
}

#[derive(clap::ValueEnum, Debug, Clone)]
pub enum ShaderLoader {
	Iris,
	Optifine,
	Vanilla,
	Canvas
}

impl ShaderLoader {
	pub fn to_modrinth(&self) -> String {
		match self {
			ShaderLoader::Iris => "iris".to_string(),
			ShaderLoader::Optifine => "optifine".to_string(),
			ShaderLoader::Vanilla => "vanilla".to_string(),
			ShaderLoader::Canvas => "canvas".to_string(),
		}
	}
}

#[derive(clap::ValueEnum, Debug, Clone)]
pub enum ModLoader {
	Babric,
	Fabric,
	Labric,
	Liteloader,
	Ornithe,
	Quilt,
	Rift,
	Risugami,
	Vanilla
}

impl ModLoader {
	pub fn to_modrinth(&self) -> String {
		match self {
			ModLoader::Babric => "babric".to_string(),
			ModLoader::Fabric => "fabric".to_string(),
			ModLoader::Labric => "legacy-fabric".to_string(),
			ModLoader::Liteloader => "liteloader".to_string(),
			ModLoader::Ornithe => "ornithe".to_string(),
			ModLoader::Quilt => "quilt".to_string(),
			ModLoader::Rift => "rift".to_string(),
			ModLoader::Risugami => "risugami".to_string(),
			ModLoader::Vanilla => "null".to_string(),
		}
	}
}

#[derive(Debug, Clone)]
pub enum VersionSpec {
	Exact(String),        // eg 26.1,
	UpTo(String),         // eg ..26.1
	From(String),         // eg 26.1..
	RangeExclusive(String, String), // eg 26.1..26.3
	RangeInclusive(String, String) // eg 26.1..=26.3
}

impl FromStr for VersionSpec {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        match s.split_once("..") {
            None => Ok(Self::Exact(s.to_string())),
            Some((a, b)) => match (a.is_empty(), b.is_empty()) {
                (true, false) => Ok(Self::UpTo(b.into())),
                (false, true) => Ok(Self::From(a.into())),
                (false, false) => {
					if let Some(b) = b.strip_prefix("=") {
						Ok(Self::RangeInclusive(a.into(), b.into()))
					} else {
						Ok(Self::RangeExclusive(a.into(), b.into()))
					}
				},
                (true, true) => Err("empty range `..`".into()),
            },
        }
    }
}

impl VersionSpec {
	pub fn write_into_facets(&self, facets: &mut Vec<Vec<String>>) {
		match self {
			VersionSpec::Exact(ver) => {
				facets.push(vec![format!("versions={}", ver)]);
			},
			VersionSpec::UpTo(ver) => {
				facets.push(vec![format!("versions<{}", ver)]);
			},
			VersionSpec::From(ver) => {
				facets.push(vec![format!("versions<{}", ver)]);
			},
			VersionSpec::RangeExclusive(ver_x, ver_y) => {
				facets.push(vec![format!("versions>{}", ver_x)]);
				facets.push(vec![format!("versions<{}", ver_y)]);
			},
			VersionSpec::RangeInclusive(ver_x, ver_y) => {
				facets.push(vec![format!("versions>{}", ver_x)]);
				facets.push(vec![format!("versions<={}", ver_y)]);
			}
		};
	}
}

fn parse_facets(kind: ModrinthProjectType, ver: Vec<VersionSpec>, mod_loader: Vec<ModLoader>, shader_loader: Vec<ShaderLoader>, category: Vec<String>) -> Vec<Vec<String>> {
	let mut facets: Vec<Vec<String>> = vec![];

	for spec in ver {
		spec.write_into_facets(&mut facets);
	}

	facets.push(vec![format!("project_type={}", kind.to_possible_value().unwrap().get_name().to_string())]);

	if !mod_loader.is_empty() {
		facets.push(mod_loader
			.iter()
			.map(|x| format!("categories={}", x.to_modrinth()))
			.collect::<Vec<String>>());
	}

	if !shader_loader.is_empty() {
		facets.push(shader_loader
			.iter()
			.map(|x| format!("categories={}", x.to_modrinth()))
			.collect::<Vec<String>>());
	}

	if !category.is_empty() {
		facets.push(category
			.iter()
			.map(|x| format!("categories={}", x))
			.collect::<Vec<String>>());
	}

	facets
}


impl ModrinthCmd {
    pub async fn handle(&self, dirs: LauncherDirs, mp: &MultiProgress) {
		let client = reqwest::Client::new();

        match &self.action {
            ModrinthAction::Search { query, version, loader, shader_loader, category, index } => {
				let req = ModrinthSearchRequest {
					query: query.clone(),
					facets: parse_facets(
						self.kind.clone(),
						version.clone(),
						loader.clone(),
						shader_loader.clone(),
						category.clone()
					),
					index: index.clone(),
					offset: 0,
					limit: 100,
				};

                let body = serde_json::to_string(&req).expect("failed to serialize search request body");

                let http_req = client.get(MODRINTH_SEARCH_ENDPOINT)
					.query(&req.queries())
                    .send()
                    .await
                    .expect("failed to send search request");

                let res = http_req.json::<ModrinthSearchResponse>()
                    .await
                    .expect("failed to parse search response");

                fn format_facets(facets: &[Vec<String>]) -> String {
                    facets
                        .iter()
                        .filter(|group| !group.is_empty())
                        .map(|group| match group.as_slice() {
                            [one] => one.clone(),
                            many => format!("({})", many.join(" || ")),
                        })
                    .collect::<Vec<_>>()
                        .join(" && ")
                }

                let facets = format_facets(&req.facets);

                println!("found {} projects that match {}", res.total_hits, facets);

                for hit in res.hits {
                    // TODO: print out hit with hit.color
					cprintln!("<s>{}</>", hit.title);
                    cprintln!("> <#5BCEFA,s>by {}</>", hit.author);
                    cprintln!("> <#F5A9B8,s>{}</>", hit.slug);
                    cprintln!("> <#FFFFFF,s>{} followers</>", hit.follows);
                    cprintln!("> <#F5A9B8,s>{}</>", hit.categories.join(" "));
                    cprintln!("> <#5BCEFA,s>{}</>\n", hit.license.id);
                }
            },
            ModrinthAction::Install { slug, version: game_version, loader, shader_loader } => {
				install(&client, dirs, slug, game_version, loader.clone(), shader_loader.clone(), false, "".to_string()).await;
            },
        }
    }
}


impl File {
	pub async fn download(&self, cli: &Client, path: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
		let res = cli.get(&self.url).send().await?;

		let pb = ProgressBar::new(res.content_length().unwrap());

		pb.set_style(ProgressStyle::default_bar()
			.template("{spinner:.green} [{elapsed_precise}] [{percent_precise}] [{wide_bar:.cyan/blue}] {pos}/{human_len} ({eta}) {msg}")
			.unwrap()
			.progress_chars("#>-"));


		let mut file = tokio::fs::File::create(&path).await?;
		let mut stream = res.bytes_stream();

		while let Some(chunk) = stream.next().await {
			let chunk = chunk?;

			file.write_all(&chunk).await?;
			pb.inc(chunk.len() as u64);
		}

		pb.finish_with_message("done");

		Ok(())
	}
}


pub async fn install(client: &Client, dirs: LauncherDirs, slug: &String, game_version: &String, loader: Option<ModLoader>, shader_loader: Option<ShaderLoader>, is_dep: bool, dep_type: String) {
	let http_req = client.get(format!("{}{}", MODRINTH_GET_ENDPOINT, slug))
		.send()
		.await
		.expect("failed to send get request");
	//println!("{:?}", http_req.text().await.unwrap());
	//panic!();

	let res = http_req.json::<GottenProject>()
		.await
		.expect("failed to parse get response");

	if !res.game_versions.contains(game_version) {
		eprintln!("mod {} doesn't support game version {}", res.title.unwrap_or(res.id), game_version);
		std::process::exit(-1);
	}

	if let Some(ref loader) = loader {
		if !res.loaders.contains(&loader.to_modrinth()) {
			eprintln!("mod {} doesn't support loader {}", res.title.unwrap_or(res.id), loader.to_possible_value().unwrap().get_name());
			std::process::exit(-1);
		}
	}


	for version in res.versions.iter().rev() {
		let mut is_this_version_being_downloaded = false;

		let version_parsed = client.get(format!("https://api.modrinth.com/v2/project/{}/version/{}", slug.clone(), version))
			.send()
			.await
			.expect("failed to send version request")
			.json::<Version>()
			.await
			.expect("failed to parse version response");

		if !version_parsed.game_versions.contains(game_version) { continue; }

		if let Some(ref loader) = loader {
			if !version_parsed.loaders.contains(&loader.to_modrinth()) { continue; }
		}

		for file in version_parsed.files {
			if is_dep {
				println!("are you sure you wanna download file '{}' from {} ({} dependency)? [Y/n]", file.filename, file.url, dep_type);
			} else {
				println!("are you sure you wanna download file '{}' from '{}'? [Y/n]", file.filename, file.url);
			}

			let mut line = String::new();
			std::io::stdin().read_line(&mut line).unwrap();

			if line.trim().is_empty() || line.trim().to_lowercase() == "y".to_string() {
				file.download(&client, dirs.mods_dir().join(file.filename.clone())).await.unwrap();

				for dep in version_parsed.dependencies {
					Box::pin(install(client, dirs.clone(), &dep.project_id, game_version, loader.clone(), shader_loader.clone(), true, dep.dependency_type)).await;
				}

				is_this_version_being_downloaded = true;

				break;
			} else {
				return;
			}
		}
		if is_this_version_being_downloaded {
			break;
		}
	}
}
