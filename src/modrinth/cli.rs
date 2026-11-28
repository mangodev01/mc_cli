use std::str::FromStr;
use color_print::cprintln;
use indicatif::MultiProgress;

use crate::util::LauncherDirs;

use super::schema;

#[derive(Debug, Clone)]
pub struct ModrinthCmd {
	pub kind: schema::ModrinthProjectType,
	pub action: ModrinthAction
}

#[derive(clap::Subcommand, Debug, Clone)]
pub enum ModrinthAction {
	#[clap(alias = "s")]
	Search {
		query: String,

		#[arg(short, long, default_value = "relevance")]
		index: schema::ModrinthSearchIndex,

		#[arg(short, long, value_delimiter = ',')]
		version: Vec<VersionSpec>,

		#[arg(short, long, value_delimiter = ',')]
		category: Vec<String>,

		#[arg(short, long, value_delimiter = ',')]
		loader: Vec<Loader>,
	},
	#[clap(alias = "i")]
	Install {
		slug: String,

		version: String,

		loader: Option<Loader>,
	}
}

#[derive(clap::Subcommand, Debug, Clone)]
pub enum ModrinthKindCmd {
	#[command(name = "mod", about = "Mods on Modrinth")]
	#[clap(alias = "m")]
	Mod {
		#[command(subcommand)]
		action: ModrinthAction,
	},

	#[command(name = "resourcepack", about = "Resource packs on Modrinth")]
	#[clap(alias = "rp")]
	ResourcePack {
		#[command(subcommand)]
		action: ModrinthAction,
	},

	#[command(name = "datapack", about = "Data packs on Modrinth")]
	#[clap(alias = "dp")]
	DataPack {
		#[command(subcommand)]
		action: ModrinthAction,
	},

	#[command(name = "shader", about = "Shaders on Modrinth")]
	#[clap(alias = "s")]
	Shader {
		#[command(subcommand)]
		action: ModrinthAction,
	},

	#[command(name = "modpack", about = "Modpacks on Modrinth")]
	#[clap(alias = "mp")]
	Modpack {
		#[command(subcommand)]
		action: ModrinthAction,
	},
}

impl From<ModrinthKindCmd> for ModrinthCmd {
	fn from(cmd: ModrinthKindCmd) -> Self {
		use schema::ModrinthProjectType as Kind;

		let (kind, action) = match cmd {
			ModrinthKindCmd::Mod { action } => (Kind::Mod, action),
			ModrinthKindCmd::ResourcePack { action } => (Kind::ResourcePack, action),
			ModrinthKindCmd::DataPack { action } => (Kind::DataPack, action),
			ModrinthKindCmd::Shader { action } => (Kind::Shader, action),
			ModrinthKindCmd::Modpack { action } => (Kind::Modpack, action),
		};

		Self { kind, action }
	}
}

#[derive(clap::ValueEnum, Debug, Clone)]
pub enum Loader {
	Babric,
	Fabric,
	Labric,
	Liteloader,
	Ornithe,
	Quilt,
	Rift,
	Risugami,
	Vanilla,
	Iris,
	Optifine,
	Canvas
}

impl Loader {
	pub fn to_modrinth(&self) -> String {
		match self {
			Loader::Babric => "babric".to_string(),
			Loader::Fabric => "fabric".to_string(),
			Loader::Labric => "legacy-fabric".to_string(),
			Loader::Liteloader => "liteloader".to_string(),
			Loader::Ornithe => "ornithe".to_string(),
			Loader::Quilt => "quilt".to_string(),
			Loader::Rift => "rift".to_string(),
			Loader::Risugami => "risugami".to_string(),
			Loader::Iris => "iris".to_string(),
			Loader::Optifine => "optifine".to_string(),
			Loader::Vanilla => "vanilla".to_string(),
			Loader::Canvas => "canvas".to_string(),
		}
	}

	pub fn is_shader(&self) -> bool {
		self.is_shader_basic() && !self.is_mod_basic()
	}

	pub fn is_mod(&self) -> bool {
		self.is_mod_basic() && !self.is_shader_basic()
	}

	pub fn is_shader_basic(&self) -> bool {
		matches!(self, Self::Vanilla | Self::Iris | Self::Optifine | Self::Canvas)
	}

	pub fn is_mod_basic(&self) -> bool {
		matches!(self, Self::Babric | Self::Fabric | Self::Labric | Self::Liteloader | Self::Ornithe | Self::Quilt | Self::Rift | Self::Risugami)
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
				facets.push(vec![format!("versions>{}", ver)]);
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

impl ModrinthCmd {
    pub async fn handle(&self, dirs: LauncherDirs, mp: &MultiProgress) -> Result<(), Box<dyn std::error::Error>> {
		let client = reqwest::Client::new();

        match &self.action {
            ModrinthAction::Search { query, version, loader, category, index } => {
				let req = schema::ModrinthSearchRequest {
					query: query.clone(),
					facets: super::parse_facets(
						self.kind.clone(),
						version.clone(),
						loader.clone(),
						category.clone()
					),
					index: index.clone(),
					offset: 0,
					limit: 100,
				};

                let body = serde_json::to_string(&req).map_err(|x| format!("failed to serialize search request body: {}", x));

                let http_req = client.get(schema::SEARCH_ENDPOINT)
					.query(&req.queries())
                    .send()
                    .await
					.map_err(|x| format!("failed to send search request: {}", x))?;

                let res = http_req.json::<schema::ModrinthSearchResponse>()
                    .await
                    .map_err(|x| format!("failed to parse search response: {}", x))?;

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
                    cprintln!("<s>by {}</>", hit.author);
                    cprintln!("> <#5BCEFA,s>{}</>", hit.versions.join(" "));
                    cprintln!("> <#F5A9B8,s>{}</>", hit.slug);
                    cprintln!("> <#FFFFFF,s>{} followers</>", hit.follows);
                    cprintln!("> <#F5A9B8,s>{}</>", hit.categories.join(" "));
                    cprintln!("> <#5BCEFA,s>{}</>\n", hit.license.id);
                }
            },
            ModrinthAction::Install { slug, version: game_version, loader } => {
				super::install(&self.kind, &client, dirs, slug, game_version, loader.clone(), false, "".to_string()).await?;
            },
        }

		Ok(())
    }
}


