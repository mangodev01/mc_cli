use std::{
	fs,
	path::PathBuf,
};
use crate::fabric_like;

use indicatif::MultiProgress;

use crate::{
	app::{McCtx, McLaunchCtx, McLoader}, babric::schema::Babric, dbg_dev, fabric::{
		get_ver, schema::{
			Fabric, FabricLoaderJSON, FabricLoaderVersion, FabricVersion,
		},
	}, mem, util, vanilla::schema::Vanilla, version,
};

pub mod schema;

/// returns the full fabric loader JSON
/// {loader} the loader version
/// {version} the minecarft version
/// {ver} the version dir
pub async fn down(
	mp: &MultiProgress,
	loader: &FabricLoaderVersion,
	version: &FabricVersion,
	ver: PathBuf,
) -> FabricLoaderJSON {
	fabric_like::intermediary(mp, version, ver.clone(), Babric::intermediary_versions(), Babric::maven()).await;

	let loader_jar_url = format!("{}{}", Fabric::maven(), loader.jar_path(Babric::id()));

	let jar_path = ver.join("fabric.jar");

	if !jar_path.exists() {
		println!("{:#?}", loader_jar_url);
		let _ = util::download_async(
			mp,
			&loader_jar_url,
			jar_path.as_path(),
			"Downloaded fabric loader jar".to_string(),
		)
		.await
		.expect("Failed to download fabric JAR");
	}

	let loader_json_url = format!("{}{}", Fabric::maven(), loader.json_path(Babric::id()));

	dbg_dev!(&loader_json_url);

	let json_path = ver.join("fabric.json");

	let loader_json = if !json_path.exists() {
		util::download_text_async(
			mp,
			&loader_json_url,
			json_path.as_path(),
			"Downloaded fabric loader JSON".to_string(),
		)
		.await
		.expect("Failed to download fabric loader JSON")
	} else {
		fs::read_to_string(json_path.as_path()).unwrap()
	};

	println!("{:#?}", loader_json);

	let parsed_json: FabricLoaderJSON =
		serde_json::from_str(&loader_json).expect("Failed to parse loader JSON");

	for lib in &parsed_json.libraries.common {
		let path_from_maven = version::maven_to_path(lib.name.clone());
		let path = format!("{}{}", lib.url, path_from_maven);
		let lib_path = ver.join("libs").join(path_from_maven.clone());
		let _ = fs::create_dir_all(lib_path.clone().parent().unwrap());
		let _ = util::download_async(
			mp,
			path.as_str(),
			&lib_path,
			"Downloaded common lib jar".to_owned(),
		)
		.await
		.expect("Failed to download server lib jar");
	}

	println!("Downloaded common libs...");

	for lib in &parsed_json.libraries.server {
		let path_from_maven = version::maven_to_path(lib.name.clone());
		let path = format!("{}{}", lib.url, path_from_maven);
		let lib_path = ver.join("libs").join(path_from_maven.clone());
		let _ = fs::create_dir_all(lib_path.clone().parent().unwrap());
		let _ = util::download_async(
			mp,
			path.as_str(),
			&lib_path,
			"Downloaded server lib jar".to_owned(),
		)
		.await
		.expect("Failed ot download server lib jar");
	}

	println!("Downloaded server libs...");

	for lib in &parsed_json.libraries.client {
		let path_from_maven = version::maven_to_path(lib.name.clone());
		let path = format!("{}{}", lib.url, path_from_maven);
		let lib_path = ver.join("libs").join(path_from_maven.clone());
		let _ = fs::create_dir_all(lib_path.clone().parent().unwrap());
		let _ = util::download_async(
			mp,
			path.as_str(),
			&lib_path,
			"Downloaded client lib jar".to_owned(),
		)
		.await
		.expect("Failed to download client lib jar");
	}
	println!("Downloaded client libs...");

	parsed_json
}

impl<'a> McLoader<'a> for Babric {
	async fn install(&mut self, ctx: McCtx<'a>) {
		let game_versions = util::download_text_no_save_async(
			ctx.mp,
			&Babric::game_versions(),
			"Downloaded fabric game versions json".to_string(),
		)
		.await
		.expect("Failed to download fabric game versions json");
		let versions: Vec<FabricVersion> = serde_json::from_str(game_versions.as_str())
			.expect("Failed to parse fabric game versions JSON");
		let ver = if let Some(version) = ctx.opt_version {
			get_ver(versions, version)
		} else {
			versions.first().unwrap().clone()
		};

		let loader_versions_json =
			util::download_text_no_save_async(ctx.mp, &Babric::loader_versions(), "".to_string())
				.await
				.expect("Failed to download loader versions JSON");
		let loader_versions: Vec<FabricLoaderVersion> = serde_json::from_str(&loader_versions_json)
			.expect("Failed to parse fabric loader versions JSON");
		let loader = if let Some(ver_str) = ctx.opt_loader_version {
			&loader_versions
				.into_iter()
				.find(|v| v.version == ver_str)
				.expect("Loader version not found")
		} else {
			loader_versions.first().expect("No loader versions found")
		};

		let (loader_version, loader_build) = (loader.version.as_str(), loader.build);

		if !mem::is_valid(ctx.limit.clone()) {
			eprintln!("Invalid memory limit");
			std::process::exit(-1);
		}

		if !mem::can_use(ctx.limit.clone()) {
			eprintln!("Your memory limit is too big");
			std::process::exit(-1);
		}

		println!(
			"Launching babric {}-{} build {} with memory limit {} and username {}",
			ver.version, loader_version, loader_build, ctx.limit, ctx.username
		);

		let vers = ctx.dirs.vers_dir();
		let ver_path = vers.join(format!("babric-{}", ver.version.clone()));

		util::create_ver_dirs(ver_path.clone());

		let mut vanilla = Vanilla::default();

		let ctx = McCtx {
			conf: ctx.conf,
			mp: ctx.mp,
			opt_version: Some(ver.version.clone()),
			limit: ctx.limit.clone(),
			version_dir: Some(&ver_path),
			username: ctx.username.clone(),
			javaagent: ctx.javaagent,
			dirs: ctx.dirs,
			opt_loader_version: None,
		};

		vanilla.install(ctx.clone()).await;

		let parsed_json = down(ctx.mp, loader, &ver, ver_path.clone()).await;

		let _ = fs::remove_dir_all(ver_path.join("libs").join("META-INF"));
		let _ = fs::remove_dir_all(
			ver_path
				.join("libs")
				.join("org")
				.join("ow2")
				.join("asm")
				.join("asm-all"),
		);

		self.main_class = parsed_json.mainClass.client;
		self.ver_dir = Some(ver_path.to_path_buf());
		self.java_exec = vanilla.java_exec;
	}

	fn launch(&self, ctx: McLaunchCtx) {
		let Some(ver_dir) = &self.ver_dir else {
			eprintln!(
				"launch called before install, version directory is not present; terminating.."
			);
			std::process::exit(-1);
		};

		fabric_like::launch(ver_dir, &self.main_class, &self.java_exec, ctx);
	}

	fn game_versions() -> String {
		"https://meta.babric.glass-launcher.net/v2/versions/game".to_string()
	}

	fn id() -> String {
		"babric".to_string()
	}

	fn loader_versions() -> String {
		"https://meta.babric.glass-launcher.net/v2/versions/loader".to_string()
	}

	fn intermediary_versions() -> String {
		"https://meta.babric.glass-launcher.net/v2/versions/intermediary".to_string()
	}

	fn maven() -> String {
		"https://maven.glass-launcher.net/babric/".to_string()
	}
}
