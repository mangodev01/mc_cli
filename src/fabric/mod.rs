use crate::app::{McCtx, McLaunchCtx, McLoader};
use indicatif::MultiProgress;
use std::fs;
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use uuid::Uuid;

use crate::dbg_dev;
use crate::fabric::schema::{
	Fabric, FabricIntermediaryVersion, FabricLoaderJSON, FabricLoaderVersion, FabricVersion,
};
use crate::vanilla::schema::Vanilla;
use crate::{mem, util, version};

pub mod schema;

pub fn get_ver(versions: Vec<FabricVersion>, version: String) -> FabricVersion {
	let mut found = false;
	let mut ver = &FabricVersion {
		version: "".to_string(),
	};

	versions.iter().any(|_ver| {
		found = _ver.version == version.clone();

		ver = _ver;

		found
	});
	ver.clone()
}

pub async fn down_intermediary(
	mp: &MultiProgress,
	loader: &FabricLoaderVersion,
	version: &FabricVersion,
	ver: PathBuf,
) {
	if ver.join("inter.jar").exists() {
		return;
	}

	let intermediary_versions_text = util::download_text_no_save_async(
		mp,
		&Fabric::intermediary_versions(),
		"Downloaded intermediary version JSON".to_string(),
	)
	.await
	.expect("Failed to download intermediary version JSON");

	let intermediaries: Vec<FabricIntermediaryVersion> =
		serde_json::from_str(intermediary_versions_text.as_str())
			.expect("Failed to deserialize intermediary version JSON");
	let mut intermediary: &FabricIntermediaryVersion = &FabricIntermediaryVersion {
		maven: "".to_string(),
		version: "".to_string(),
	};

	intermediaries.iter().any(|i| {
		if i.version == version.version {
			intermediary = i;
			return true;
		}
		false
	});

	let maven_path = version::maven_to_path(intermediary.maven.clone());
	let maven_path_with_domain = format!("{}{}", Fabric::maven(), maven_path);
	dbg_dev!(&maven_path_with_domain);
	let _ = util::download_async(
		mp,
		maven_path_with_domain.as_str(),
		ver.join("inter.jar").as_ref(),
		"Downloaded intermediary...".to_string(),
	)
	.await
	.expect("Failed to download intermediary");
}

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
	down_intermediary(mp, loader, version, ver.clone()).await;

	let loader_jar_url = format!("{}{}", Fabric::maven(), loader.jar_path(Fabric::id()));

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

	let loader_json_url = format!("{}{}", Fabric::maven(), loader.json_path(Fabric::id()));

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

impl<'a> McLoader<'a> for schema::Fabric {
	async fn install(&mut self, ctx: McCtx<'a>) {
		let game_versions = util::download_text_no_save_async(
			ctx.mp,
			&Fabric::game_versions(),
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
			util::download_text_no_save_async(ctx.mp, &Fabric::loader_versions(), "".to_string())
				.await
				.expect("Failed to download loader versions JSON");

		let loader_versions: Vec<FabricLoaderVersion> = serde_json::from_str(&loader_versions_json)
			.expect("Failed to parse fabric loader versions JSON");
		let loader = if let Some(ref ver_str) = ctx.opt_loader_version {
			&loader_versions
				.into_iter()
				.find(|v| v.version == *ver_str)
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
			"Launching fabric {}-{} build {} with memory limit {} and username {}",
			ver.version, loader_version, loader_build, ctx.limit, ctx.username
		);

		let vers = ctx.dirs.vers_dir.clone();
		let ver_path = vers.join(format!("fabric-{}", ver.version.clone()));

		util::create_ver_dirs(ctx.dirs.clone(), ver_path.clone());

		let mut vanilla = Vanilla::default();

		let ctx = McCtx {
			mp: ctx.mp,
			opt_version: Some(ver.version.clone()),
			limit: ctx.limit.clone(),
			version_dir: Some(&ver_path),
			username: ctx.username.clone(),
			javaagent: ctx.javaagent,
			dirs: ctx.dirs,
			opt_loader_version: ctx.opt_loader_version,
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

		let asm = ver_path
			.join("libs")
			.join("org")
			.join("ow2")
			.join("asm")
			.join("asm");
		let entries = fs::read_dir(&asm)
			.expect("Failed to read lib dir")
			.filter_map(|e| e.ok())
			.filter(|e| e.file_type().map(|ft| ft.is_dir()).unwrap_or(false));

		let mut min_dir: Option<(f64, String)> = None;
		let mut len = 0;

		for entry in entries {
			len += 1;
			let name = entry.file_name().into_string().unwrap_or_default();
			if let Ok(num) = name.parse::<f64>() {
				match min_dir {
					Some((min_val, _)) if num < min_val => {
						min_dir = Some((num, name));
					}
					None => {
						min_dir = Some((num, name));
					}
					_ => {}
				}
			}
		}

		if let Some((_, dir_name)) = min_dir {
			if len > 1 {
				let _ = fs::remove_dir_all(asm.join(Path::new(&dir_name)));
			}
		} else {
			println!("No numeric-named directories found.");
		}

		self.ver_dir = Some(ver_path);
		self.main_class = parsed_json.mainClass.client;
	}

	fn launch(&self, ctx: McLaunchCtx) {
		let Some(ver_dir) = &self.ver_dir else {
			eprintln!(
				"launch called before install, version directory is not present; terminating.."
			);
			std::process::exit(-1);
		};

		println!("Launching minecraft client...");
		let main_class = dbg_dev!(&self.main_class);
		let game_dir = ver_dir.join("game");
		let _ = fs::create_dir_all(&game_dir);

		let mut classpath: String = "".to_owned();
		let libs = util::list_files_recursively(&ver_dir.join("libs"));
		let libs = libs
			.iter()
			.filter(|p| matches!(p.extension().and_then(|e| e.to_str()), Some("jar" | "zip")));
		let sep = if cfg!(target_os = "windows") {
			';'
		} else {
			':'
		};

		for lib in libs {
			classpath.push_str(lib.to_str().unwrap());
			classpath.push(sep);
		}

		classpath.push_str(ver_dir.join("inter.jar").to_str().unwrap());
		classpath.push(sep);
		classpath.push_str(ver_dir.join("client.jar").to_str().unwrap());
		classpath.push(sep);
		classpath.push_str(ver_dir.join("fabric.jar").to_str().unwrap());

		let mut cmd: Vec<String> = vec![];
		if cfg!(target_os = "macos") {
			cmd.push("-XstartOnFirstThread".to_owned());
		}
		cmd.push("-cp".to_owned());
		cmd.push(classpath);
		cmd.push(self.main_class.clone());
		cmd.push("--gameDir".to_string());
		let game_dir = dbg_dev!(
			ver_dir
				.parent()
				.unwrap()
				.parent()
				.unwrap()
				.join("game")
				.to_str()
				.unwrap()
				.to_owned()
		);
		cmd.push(game_dir.clone());

		cmd.push("--assetsDir".to_string());
		let assets_dir = dbg_dev!(
			ver_dir
				.parent()
				.unwrap()
				.parent()
				.unwrap()
				.join("assets")
				.to_str()
				.unwrap()
				.to_string()
		);
		cmd.push(assets_dir);
		cmd.push("--assetIndex".to_string());
		let ver = ver_dir
			.file_name()
			.unwrap()
			.to_str()
			.unwrap()
			.replace("fabric-", "");
		cmd.push(ver);
		cmd.push("--uuid".to_string());
		cmd.push(Uuid::new_v4().to_string());

		cmd.push("--username".to_string());
		cmd.push(ctx.username);

		let mut process = Command::new("java")
			.current_dir(game_dir)
			.args(&cmd)
			.stdout(Stdio::piped())
			.spawn()
			.expect("Failed to run Minecraft");

		let stdout = process.stdout.take().expect("Failed to take stdout");
		let reader = BufReader::new(stdout);
		for line in reader.lines() {
			let line = line.expect("Failed to read stdout line");
			println!("{}", line);
		}

		let status = process.wait().expect("Failed to wait for child");
		println!("exited with {}", status);
	}

	fn game_versions() -> String {
		"https://meta.fabricmc.net/v2/versions/game".to_owned()
	}

	fn loader_versions() -> String {
		"https://meta.fabricmc.net/v2/versions/loader".to_owned()
	}

	fn intermediary_versions() -> String {
		"https://meta.fabricmc.net/v2/versions/intermediary".to_owned()
	}

	fn maven() -> String {
		"https://maven.fabricmc.net/".to_owned()
	}

	fn id() -> String {
		"fabric".to_string()
	}
}
