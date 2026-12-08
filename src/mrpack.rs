use std::{
	collections::HashMap,
	io::{Cursor, Read as _},
	path::PathBuf,
};

use color_print::ceprintln;
use indicatif::MultiProgress;

use crate::{fs, util::{self, LauncherDirs}};

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MrpackEnv {
	pub client: SideType,
	pub server: SideType,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub enum SideType {
	#[serde(rename = "required")]
	Required,

	#[serde(rename = "optional")]
	Optional,

	#[serde(rename = "unsupported")]
	Unsupported,
}

fn empty_hashmap() -> HashMap<String, String> {
	HashMap::new()
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MrpackFile {
	pub path: String,
	pub env: MrpackEnv,
	pub downloads: Vec<String>,
	pub file_size: u32,
	/// dependency 2 version
	#[serde(default = "empty_hashmap")]
	pub dependencies: HashMap<String, String>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MrpackIndexJson {
	pub format_version: u8,
	pub game: String,
	pub version_id: String,
	pub name: String,
	pub summary: Option<String>,
	pub files: Vec<MrpackFile>,
}

pub async fn install(dirs: &LauncherDirs, mrpack: PathBuf) {
	let mp = MultiProgress::new();

	let contents = match std::fs::read(mrpack) {
		Ok(mrpack) => mrpack,
		Err(e) => {
			eprintln!("error while trying to read mrpack: {e}");
			std::process::exit(-1);
		}
	};

	let cur = Cursor::new(contents);

	let mut archive = match zip::ZipArchive::new(cur) {
		Ok(archive) => archive,
		Err(e) => {
			eprintln!("error while trying to read mrpack as zip: {e}");
			std::process::exit(-1);
		}
	};

	let mut index = match archive.by_name("modrinth.index.json") {
		Ok(index) => index,
		Err(e) => {
			eprintln!("no modrinth.index.json found in mrpack: {e}");
			std::process::exit(-1);
		}
	};

	let mut index_json = String::new();

	if let Err(e) = index.read_to_string(&mut index_json) {
		eprintln!("failed to read modrinth.index.json from mrpack: {e}");
		std::process::exit(-1);
	};

	let parsed: MrpackIndexJson = match serde_json::from_str(&index_json) {
		Ok(x) => x,
		Err(e) => {
			eprintln!("failed to parse modrinth.index.json: {e}");
			std::process::exit(-1);
		}
	};

	if parsed.game != "minecraft" {
		eprintln!("non-minecraft modpacks unsupported");
		std::process::exit(-1);
	}

	let mut prompt = String::new();

	prompt.push_str(&format!(
		"are you sure you wanna install '{}' version {}?\n",
		parsed.name, parsed.version_id
	));

	if let Some(summary) = parsed.summary {
		prompt.push_str(&format!("[{}]\n", summary));
	}

	parsed.files.iter().for_each(|file| {
		let dependencies = file
			.dependencies
			.iter()
			.map(|(name, version)| format!("{name}@{version}"))
			.collect::<Vec<_>>()
			.join(", ");

		let f = format!("{} [{}]", file.path, dependencies);

		let mods = f.strip_prefix("mods/").unwrap_or(&f);

		let res = &mods.strip_prefix("resourcepacks/").unwrap_or(mods);

		prompt.push_str(&format!("| {}\n", res));
	});

	let confirmed = inquire::prompt_confirmation(prompt).unwrap_or_else(|e| {
		ceprintln!(
			"<r>failed to prompt confirmation for installing modpack: {}</r>",
			e
		);
		std::process::exit(-1);
	});

	if confirmed {
		for file in parsed.files {
			if file.env.client == SideType::Unsupported {
				println!("skipping {} - unsupported for client-side", file.path);
				continue;
			}

			let Some(dest) = fs::safe_join(&dirs.game_dir(), &file.path) else {
				ceprintln!("<r>unsafe path in mrpack: {}</>", file.path);
				std::process::exit(-1);
			};

			if let Some(p) = dest.parent() {
				tokio::fs::create_dir_all(p)
					.await
					.unwrap_or_default();
			}

			let mut file_downloaded = false;

			for download in file.downloads {
				match util::download_async(
					&mp,
					&download,
					&dest,
					format!("downloaded {}", file.path),
				)
				.await
				{
					Ok(_) => file_downloaded = true,
					Err(_) => continue,
				};
			}

			if !file_downloaded {
				eprintln!("failed to download file {}, terminating...", file.path);
				std::process::exit(-1);
			}
		}
	} else {
		eprintln!("cancelled modpack installation, terminating");
		std::process::exit(-1);
	}
}

// MEOWWWWWWWW
