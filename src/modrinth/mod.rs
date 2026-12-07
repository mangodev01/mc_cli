pub mod cli;
pub mod schema;

use std::{
	collections::HashSet,
	path::PathBuf,
	sync::{Arc, Mutex},
};

use clap::ValueEnum;
use indicatif::MultiProgress;

use crate::{fs, mrpack, util::LauncherDirs};

use futures::StreamExt;
use indicatif::{ProgressBar, ProgressStyle};
use reqwest::Client;
use tokio::io::AsyncWriteExt;

fn parse_facets(
	kind: schema::ModrinthProjectType,
	ver: Vec<cli::VersionSpec>,
	loader: Vec<cli::Loader>,
	category: Vec<String>,
) -> Vec<Vec<String>> {
	let mut facets: Vec<Vec<String>> = vec![];

	for spec in ver {
		spec.write_into_facets(&mut facets);
	}

	facets.push(vec![format!(
		"project_type={}",
		kind.to_possible_value().unwrap().get_name().to_string()
	)]);

	if !loader.is_empty() {
		facets.push(
			loader
				.iter()
				.map(|x| format!("categories={}", x.to_modrinth()))
				.collect::<Vec<String>>(),
		);
	}

	if !category.is_empty() {
		facets.push(
			category
				.iter()
				.map(|x| format!("categories={}", x))
				.collect::<Vec<String>>(),
		);
	}

	facets
}

impl schema::File {
	pub async fn download(
		&self,
		cli: &Client,
		path: PathBuf,
	) -> Result<(), Box<dyn std::error::Error>> {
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

fn version_dir(
	dirs: &LauncherDirs,
	game_version: &String,
	loader: Option<&cli::Loader>,
) -> PathBuf {
	let name = match loader {
		Some(cli::Loader::Vanilla | cli::Loader::Iris | cli::Loader::Optifine | cli::Loader::Canvas)
		| None => game_version.clone(),
		Some(loader) => format!(
			"{}-{}",
			loader.to_possible_value().unwrap().get_name(),
			game_version
		),
	};

	dirs.vers_dir().join(name)
}

pub async fn install(
	kind: &schema::ModrinthProjectType,
	client: &Client,
	dirs: LauncherDirs,
	slug: &String,
	game_version: &String,
	loader: Option<cli::Loader>,
	yes: bool
) -> Result<(), Box<dyn std::error::Error>> {
	let ver_dir = version_dir(&dirs, game_version, loader.as_ref());
	let dirs = dirs.with_version_dir(ver_dir);

	install_inner(
		kind,
		client,
		dirs,
		slug,
		game_version,
		loader,
		String::new(),
		Arc::new(Mutex::new(HashSet::new())),
		yes
	)
	.await
}

#[allow(clippy::too_many_arguments)]
async fn install_inner(
	kind: &schema::ModrinthProjectType,
	client: &Client,
	dirs: LauncherDirs,
	slug: &String,
	game_version: &String,
	loader: Option<cli::Loader>,
	dep_type: String,
	visited: Arc<Mutex<HashSet<String>>>,
	yes: bool
) -> Result<(), Box<dyn std::error::Error>> {
	if dep_type == "embedded" && matches!(kind, schema::ModrinthProjectType::Modpack) {
		return Ok(());
	}

	let http_req = client
		.get(format!("{}{}", schema::GET_ENDPOINT, slug))
		.send()
		.await
		.map_err(|x| format!("failed to send get project request: {}", x))?;

	let res = http_req
		.json::<schema::GottenProject>()
		.await
		.expect("failed to parse get response");

	let name = res.title.clone().unwrap_or_else(|| res.id.clone());

	if !visited.lock().unwrap().insert(res.id.clone()) {
		return Ok(());
	}

	if !dep_type.is_empty() {
		if !res.game_versions.contains(game_version) {
			return Ok(());
		}

		if let Some(ref loader) = loader && !res.loaders.contains(&loader.to_modrinth()) {
			return Ok(());
		}
	}

	res.game_versions
		.contains(game_version)
		.ok_or_else(|| format!("mod {} doesn't support game version {}", name, game_version))?;

	if let Some(ref loader) = loader {
		res.loaders.contains(&loader.to_modrinth()).ok_or_else(|| {
			format!(
				"{} {} doesn't support loader {}",
				kind.to_possible_value().unwrap().get_name(),
				name,
				loader.to_possible_value().unwrap().get_name()
			)
		})?;
	}

	let mut query: Vec<(&str, String)> = vec![(
		"game_versions",
		serde_json::json!([game_version]).to_string(),
	)];

	if let Some(ref loader) = loader {
		query.push((
			"loaders",
			serde_json::json!([loader.to_modrinth()]).to_string(),
		));
	}

	let versions = client
		.get(schema::get_versions_url(slug.clone()))
		.query(&query)
		.send()
		.await
		.map_err(|x| format!("failed to send versions request: {}", x))?
		.json::<Vec<schema::Version>>()
		.await
		.map_err(|x| format!("failed to parse versions response: {}", x))?;

	'label: for version in versions {
		// TODO: let user choose what version to download
		if let Some(file) = version.files.iter().find(|x| x.primary) {
			let download = if !yes {
				inquire::prompt_confirmation(if !dep_type.is_empty() {
					format!(
						"are you sure you wanna download file '{}' from '{}' ({} dependency)?",
						file.filename, file.url, dep_type
					)
				} else {
					format!(
						"are you sure you wanna download file '{}' from '{}'?",
						file.filename, file.url
					)
				}).is_ok_and(|x| x)
			} else {
				true
			};

			if download {
				let dir = dirs.dir_for_modrinth(kind).ok_or("unimplemented")?;

				let file_name = fs::safe_file_name(&file.filename)
					.ok_or_else(|| format!("unsafe filename from modrinth: {}", file.filename))?;
				let download_path = dir.join(file_name);

				file.download(client, download_path.clone()).await.unwrap();

				if matches!(kind, schema::ModrinthProjectType::Modpack) {
					mrpack::install(dirs.clone(), MultiProgress::new(), download_path).await;
				}

				for dep in &version.dependencies {
					if dep.dependency_type == "incompatible" {
						continue;
					}

					let Some(ref dep_id) = dep.project_id else {
						continue;
					};


					Box::pin(install_inner(
						kind,
						client,
						dirs.clone(),
						dep_id,
						game_version,
						loader.clone(),
						dep.dependency_type.clone(),
						visited.clone(),
						yes
					))
					.await?;
				}

				break 'label;
			} else {
				return Ok(());
			}
		}
	}

	Ok(())
}
