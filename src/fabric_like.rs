use std::path::Path;

use crate::{
	app::{McLaunchCtx, McLoader},
	dbg_dev,
	fabric::schema::{FabricIntermediaryVersion, FabricLib, FabricLoaderJson, FabricLoaderVersion, FabricVersion},
	state,
	util::LauncherDirs,
	vanilla::schema::{Vanilla, VanillaVersionJson},
	version,
};

pub async fn after_down(dirs: &LauncherDirs) {
	tokio::fs::remove_dir_all(dirs.libs_dir().join("META-INF"))
		.await
		.unwrap_or_default();

	let asm = dirs.libs_dir().join("org/ow2/asm/asm");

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
	}
}

pub async fn down<T: for<'a> McLoader<'a>>(
	loader: &FabricLoaderVersion,
	version: &FabricVersion,
	ver: &Path,
) -> FabricLoaderJson {
	let state = state::LauncherState::get();
	let dirs = state.dirs.clone().with_version_dir(ver);

	intermediary(version, ver, T::intermediary_versions(), T::intermediary_maven()).await;

	let loader_jar_url = format!("{}{}", T::maven(), loader.jar_path(T::id()));

	let jar_path = dirs.fabric_jar();

	if !jar_path.exists() {
		state
			.http
			.to(jar_path)
			.get_bytes(&loader_jar_url, "downloaded fabric loader jar")
			.await
			.expect("failed to download fabric jar");
	}

	let loader_json_url = format!("{}{}", T::maven(), loader.json_path(T::id()));
	dbg_dev!(&loader_json_url);

	let loader_json = state
		.http
		.to(dirs.fabric_json())
		.json_cached::<FabricLoaderJson>(&loader_json_url, "downloaded fabric loader json")
		.await
		.expect("failed to download fabric loader json");

	let download_libs_for = async |target: &[FabricLib]| {
		for lib in target {
			let path_from_maven = version::maven_to_path(&lib.name);

			let path = format!("{}{}", lib.url, path_from_maven);
			let lib_path = ver.join("libs").join(path_from_maven);

			tokio::fs::create_dir_all(lib_path.parent().unwrap())
				.await
				.unwrap_or_default();

			state
				.http
				.to(lib_path)
				.get_bytes(&path, "downloaded lib jar")
				.await
				.expect("failed to download lib jar");
		}
	};

	download_libs_for(&loader_json.libraries.common).await;
	download_libs_for(&loader_json.libraries.client).await;

	loader_json
}

pub fn launch(ver_dir: &Path, main_class: &str, java_exec: &str, mut ctx: McLaunchCtx) {
	let state = state::LauncherState::get();
	let dirs = state.dirs.clone().with_version_dir(ver_dir);
	let text = std::fs::read_to_string(dirs.ver_json()).expect("failed to read version.json");
	let json: VanillaVersionJson = serde_json::from_str(&text).expect("failed to parse version.json");

	ctx.extra_classpath.push(dirs.inter_jar());
	ctx.extra_classpath.push(dirs.fabric_jar());

	let mut vanilla = Vanilla::new(Some(json), Some(ver_dir.to_path_buf()), main_class.to_owned(), false);
	vanilla.java_exec = java_exec.to_owned();

	vanilla.launch(ctx);
}

pub async fn intermediary(version: &FabricVersion, ver: &Path, intermediary_versions: String, maven: String) {
	let state = state::LauncherState::get();
	let dirs = state.dirs.clone().with_version_dir(ver);

	if dirs.inter_jar().exists() {
		return;
	}

	let intermediaries = state
		.http
		.json::<Vec<FabricIntermediaryVersion>>(&intermediary_versions, "downloaded intermediary version json")
		.await
		.expect("failed to download intermediary version Json");

	if let Some(i) = intermediaries.iter().find(|i| i.version == version.version) {
		let maven_path = version::maven_to_path(&i.maven);
		let maven_path_with_domain = format!("{}{}", maven, maven_path);

		state
			.http
			.to(dirs.inter_jar())
			.get_bytes(maven_path_with_domain, "downloaded intermediary...")
			.await
			.expect("failed to download intermediary");
	} else {
		println!("couldn't find intermediary for this version");
	}
}
