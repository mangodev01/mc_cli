use std::path::Path;

use indicatif::MultiProgress;

use crate::{app::{McLaunchCtx, McLoader}, dbg_dev, fabric::schema::{FabricIntermediaryVersion, FabricLoaderJSON, FabricLoaderVersion, FabricVersion}, util, vanilla::schema::{Vanilla, VanillaVersionJson}, version};

pub async fn after_down(ver_path: &Path) {
	tokio::fs::remove_dir_all(ver_path.join("libs").join("META-INF"))
		.await
		.unwrap_or_default();

	let asm = ver_path
		.join("libs")
		.join("org")
		.join("ow2")
		.join("asm")
		.join("asm");
	let entries = std::fs::read_dir(&asm)
		.expect("failed to read lib dir")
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
			let _ = std::fs::remove_dir_all(asm.join(Path::new(&dir_name)));
		}
	} else {
		println!("No numeric-named directories found.");
	}
}

pub async fn down<T: for<'a> McLoader<'a>>(
	mp: &MultiProgress,
	loader: &FabricLoaderVersion,
	version: &FabricVersion,
	ver: &Path,
) -> FabricLoaderJSON {
	intermediary(mp, version, ver, T::intermediary_versions(), T::intermediary_maven()).await;

	let loader_jar_url = format!(
		"{}{}",
        T::maven(),
		loader.jar_path(T::id())
	);

	let jar_path = ver.join("fabric.jar");

	if !jar_path.exists() {
		println!("{:#?}", loader_jar_url);
		let _ = util::download_async(
			mp,
			&loader_jar_url,
			jar_path.as_path(),
			"downloaded fabric loader jar".to_string(),
		)
		.await
		.expect("failed to download fabric jar");
	}

	let loader_json_url = format!(
		"{}{}",
        T::maven(),
		loader.json_path(T::id())
	);
	dbg_dev!(&loader_json_url);

	let json_path = ver.join("fabric.json");

	let loader_json = if !json_path.exists() {
		util::download_text_async(
			mp,
			&loader_json_url,
			json_path.as_path(),
			"downloaded fabric loader json".to_string(),
		)
		.await
		.expect("failed to download fabric loader json")
	} else {
		std::fs::read_to_string(json_path.as_path()).unwrap()
	};

	println!("{:#?}", loader_json);
	let parsed_json: FabricLoaderJSON =
		serde_json::from_str(&loader_json).expect("failed to parse loader JSON");

	for lib in &parsed_json.libraries.common {
		let path_from_maven = version::maven_to_path(lib.name.clone());
		let path = format!("{}{}", lib.url, path_from_maven);
		let lib_path = ver.join("libs").join(path_from_maven.clone());
		let _ = std::fs::create_dir_all(lib_path.clone().parent().unwrap());
		let _ = util::download_async(
			mp,
			path.as_str(),
			&lib_path,
			"downloaded common lib jar".to_owned(),
		)
		.await
		.expect("failed to download common lib jar");
	}

	println!("downloaded common libs...");

	for lib in &parsed_json.libraries.server {
		let path_from_maven = version::maven_to_path(lib.name.clone());
		let path = format!("{}{}", lib.url, path_from_maven);
		let lib_path = ver.join("libs").join(path_from_maven.clone());
		let _ = std::fs::create_dir_all(lib_path.clone().parent().unwrap());
		let _ = util::download_async(
			mp,
			path.as_str(),
			&lib_path,
			"downloaded server lib jar".to_owned(),
		)
		.await
		.expect("failed to download server lib jar");
	}

	println!("downloaded server libs...");

	for lib in &parsed_json.libraries.client {
		let path_from_maven = version::maven_to_path(lib.name.clone());
		let path = format!("{}{}", lib.url, path_from_maven);
		let lib_path = ver.join("libs").join(path_from_maven.clone());
		let _ = std::fs::create_dir_all(lib_path.clone().parent().unwrap());
		let _ = util::download_async(
			mp,
			path.as_str(),
			&lib_path,
			"downloaded client lib jar".to_owned(),
		)
		.await
		.expect("failed to download client lib jar");
	}
	println!("downloaded client libs...");

	parsed_json
}


pub fn launch(ver_dir: &Path, main_class: &str, java_exec: &str, mut ctx: McLaunchCtx) {
	let text =
		std::fs::read_to_string(ver_dir.join("version.json")).expect("failed to read version.json");
	let json: VanillaVersionJson =
		serde_json::from_str(&text).expect("failed to parse version.json");

	ctx.extra_classpath.push(ver_dir.join("inter.jar"));
	ctx.extra_classpath.push(ver_dir.join("fabric.jar"));

	let mut vanilla = Vanilla::new(
		Some(json),
		Some(ver_dir.to_path_buf()),
		main_class.to_owned(),
		false,
	);
	vanilla.java_exec = java_exec.to_owned();

	vanilla.launch(ctx);
}

pub async fn intermediary(mp: &MultiProgress, version: &FabricVersion, ver: &Path, intermediary_versions: String, maven: String) {
	if ver.join("inter.jar").exists() {
		return;
	}

	let intermediary_versions_text = util::download_text_no_save_async(
		mp,
		&intermediary_versions,
		"downloaded intermediary version JSON".to_string(),
	)
	.await
	.expect("failed to download intermediary version JSON");

	let intermediaries: Vec<FabricIntermediaryVersion> =
		serde_json::from_str(intermediary_versions_text.as_str())
			.expect("failed to deserialize intermediary version JSON");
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
	let maven_path_with_domain = format!("{}{}", maven, maven_path);
	dbg_dev!(&maven_path_with_domain);
	let _ = util::download_async(
		mp,
		maven_path_with_domain.as_str(),
		ver.join("inter.jar").as_ref(),
		"downloaded intermediary...".to_string(),
	)
	.await
	.expect("failed to download intermediary");
}

