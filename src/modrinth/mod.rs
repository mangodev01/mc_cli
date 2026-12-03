pub mod cli;
pub mod schema;

use std::{
	collections::HashSet,
	path::PathBuf,
	sync::{Arc, Mutex},
};

use clap::ValueEnum;
use color_print::cprintln;
use indicatif::MultiProgress;

use crate::{mrpack, util::LauncherDirs};

use futures_util::StreamExt;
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

pub async fn install(
	kind: &schema::ModrinthProjectType,
	client: &Client,
	dirs: LauncherDirs,
	slug: &String,
	game_version: &String,
	loader: Option<cli::Loader>,
) -> Result<(), Box<dyn std::error::Error>> {
	install_inner(
		kind,
		client,
		dirs,
		slug,
		game_version,
		loader,
		String::new(),
		Arc::new(Mutex::new(HashSet::new())),
	)
	.await
}

async fn install_inner(
	kind: &schema::ModrinthProjectType,
	client: &Client,
	dirs: LauncherDirs,
	slug: &String,
	game_version: &String,
	loader: Option<cli::Loader>,
	dep_type: String,
	visited: Arc<Mutex<HashSet<String>>>,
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

	'label: for version in res.versions.iter().rev() {
		cprintln!("<dim>trying version {}</>", version);

		let version_parsed = client
			.get(schema::get_version_url(slug.clone(), version))
			.send()
			.await
			.map_err(|x| format!("failed to send version request: {}", x))?
			.json::<schema::Version>()
			.await
			.map_err(|x| format!("failed to parse version response: {}", x))?;

		if !version_parsed.game_versions.contains(game_version) {
			continue;
		}

		if let Some(ref loader) = loader
			&& !version_parsed.loaders.contains(&loader.to_modrinth())
		{
			continue;
		}

		// TODO: let user choose what version to download
		if let Some(file) = version_parsed.files.into_iter().next() {
			if inquire::prompt_confirmation(if !dep_type.is_empty() {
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
			.is_ok_and(|x| x)
			{
				let dir = dirs.dir_for_modrinth(kind).ok_or("unimplemented")?;

				let download_path = dir.join(file.filename.clone());

				file.download(client, download_path.clone()).await.unwrap();

				if matches!(kind, schema::ModrinthProjectType::Modpack) {
					mrpack::install(dirs.clone(), MultiProgress::new(), download_path).await;
				}

				for dep in version_parsed.dependencies {
					if dep.dependency_type == "incompatible" {
						continue;
					}

					let Some(dep_id) = dep.project_id else {
						continue;
					};

					Box::pin(install_inner(
						kind,
						client,
						dirs.clone(),
						&dep_id,
						game_version,
						loader.clone(),
						dep.dependency_type,
						visited.clone(),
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
