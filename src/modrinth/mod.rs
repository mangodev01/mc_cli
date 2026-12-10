pub mod cli;
pub mod schema;

use std::{
	collections::HashSet,
	path::{Path, PathBuf},
	sync::{Arc, Mutex},
};

use anyhow::{Context, ensure};
use clap::ValueEnum;

use crate::{fs, mrpack, state, util::LauncherDirs};

use futures::StreamExt;
use indicatif::{ProgressBar, ProgressStyle};
use tokio::io::AsyncWriteExt;

fn parse_facets(
	kind: &schema::ModrinthProjectType,
	ver: &Vec<cli::VersionSpec>,
	loader: &[cli::Loader],
	category: &[String],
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
	pub async fn download(&self, path: &Path) -> anyhow::Result<()> {
		let state = state::LauncherState::get();
		let res = state.http.cli.get(&self.url).send().await?.error_for_status()?;

		let pb = ProgressBar::new(res.content_length().unwrap_or(0));

		pb.set_style(
			ProgressStyle::default_bar()
				.template(
					"{spinner:.green} [{elapsed_precise}] [{percent_precise}] [{wide_bar:.cyan/blue}] {pos}/{human_len} ({eta}) {msg}",
				)
				.unwrap()
				.progress_chars("#>-"),
		);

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

fn version_dir(dirs: &LauncherDirs, game_version: &String, loader: Option<&cli::Loader>) -> PathBuf {
	match loader {
		Some(cli::Loader::Vanilla | cli::Loader::Iris | cli::Loader::Optifine | cli::Loader::Canvas) | None => {
			dirs.vers_dir().join(game_version)
		}

		Some(loader) => dirs.vers_dir().join(format!(
			"{}-{}",
			loader.to_possible_value().unwrap().get_name(),
			game_version
		)),
	}
}

pub async fn install(
	kind: &schema::ModrinthProjectType,
	slug: &String,
	game_version: &String,
	loader: Option<&cli::Loader>,
	yes: bool,
) -> anyhow::Result<()> {
	let state = state::LauncherState::get();
	let ver_dir = version_dir(&state.dirs, game_version, loader);
	let dirs = state.dirs.clone().with_version_dir(ver_dir);

	install_inner(
		kind,
		&dirs,
		slug,
		game_version,
		loader,
		"",
		Arc::new(Mutex::new(HashSet::new())),
		yes,
	)
	.await
}

async fn install_inner(
	kind: &schema::ModrinthProjectType,
	dirs: &LauncherDirs,
	slug: &String,
	game_version: &String,
	loader: Option<&cli::Loader>,
	dep_type: &str,
	visited: Arc<Mutex<HashSet<String>>>,
	yes: bool,
) -> anyhow::Result<()> {
	let state = state::LauncherState::get();

	if dep_type == "embedded" && matches!(kind, schema::ModrinthProjectType::Modpack) {
		return Ok(());
	}

	let http_req = state
		.http
		.cli
		.get(format!("{}{}", schema::GET_ENDPOINT, slug))
		.send()
		.await
		//.map_err(|x| format!("failed to send get project request: {}", x))?;
		.context("failed to send get project request")?;

	let res = http_req
		.json::<schema::GottenProject>()
		.await
		.context("failed to parse get response")?;

	let name = res.title.unwrap_or_else(|| res.id.clone());

	if !visited.lock().unwrap().insert(res.id) {
		return Ok(());
	}

	if !dep_type.is_empty() {
		if !res.game_versions.contains(game_version) {
			return Ok(());
		}

		if let Some(loader) = loader
			&& !res.loaders.contains(&loader.to_modrinth())
		{
			return Ok(());
		}
	}

	ensure!(
		res.game_versions.contains(game_version),
		"mod {} doesnt support game version {}",
		name,
		game_version
	);

	if let Some(loader) = loader {
		ensure!(
			res.loaders.contains(&loader.to_modrinth()),
			format!(
				"{} {} doesn't support loader {}",
				kind.to_possible_value().unwrap().get_name(),
				name,
				loader.to_possible_value().unwrap().get_name()
			)
		);
	}

	let mut query: Vec<(&str, String)> = vec![("game_versions", serde_json::json!([game_version]).to_string())];

	if let Some(loader) = loader {
		query.push(("loaders", serde_json::json!([loader.to_modrinth()]).to_string()));
	}

	let versions = state
		.http
		.cli
		.get(schema::get_versions_url(slug))
		.query(&query)
		.send()
		.await
		.context("failed to send versions request")?
		.json::<Vec<schema::Version>>()
		.await
		.context("failed to parse versions response")?;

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
				})
				.context("failed to prompt for confirmation")?
			} else {
				true
			};

			if download {
				let dir = dirs.dir_for_modrinth(kind).context("unimplemented")?;

				let file_name = fs::safe_file_name(&file.filename)
					.with_context(|| format!("unsafe filename from modrinth: {}", file.filename))?;

				let download_path = dir.join(file_name);

				file.download(&download_path)
					.await
					.with_context(|| format!("failed to download {}", download_path.display()))?;

				if matches!(kind, schema::ModrinthProjectType::Modpack) {
					mrpack::install(download_path).await;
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
						dirs,
						dep_id,
						game_version,
						loader,
						&dep.dependency_type,
						Arc::clone(&visited),
						yes,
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
