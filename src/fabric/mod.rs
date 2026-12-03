use crate::app::{McCtx, McLaunchCtx, McLoader};
use std::fs;
use std::path::Path;
use crate::fabric_like;

use crate::fabric::schema::{
	Fabric, FabricLoaderVersion, FabricVersion,
};
use crate::vanilla::schema::Vanilla;
use crate::{mem, util};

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

impl<'a> McLoader<'a> for schema::Fabric {
	async fn install(&mut self, ctx: McCtx<'a>) {
		let game_versions = util::download_text_no_save_async(
			ctx.mp,
			&Fabric::game_versions(),
			"downloaded fabric game versions json".to_string(),
		)
		.await
		.expect("failed to download fabric game versions json");

		let versions: Vec<FabricVersion> = serde_json::from_str(game_versions.as_str())
			.expect("failed to parse fabric game versions JSON");
		let ver = if let Some(version) = ctx.opt_version {
			get_ver(versions, version)
		} else {
			versions.first().unwrap().clone()
		};

		let loader_versions_json =
			util::download_text_no_save_async(ctx.mp, &Fabric::loader_versions(), "".to_string())
				.await
				.expect("failed to download loader versions JSON");

		let loader_versions: Vec<FabricLoaderVersion> = serde_json::from_str(&loader_versions_json)
			.expect("failed to parse fabric loader versions JSON");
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
			eprintln!("memory limit exceeds the max");
			std::process::exit(-1);
		}

		println!(
			"Launching fabric {}-{} build {} with memory limit {} and username {}",
			ver.version, loader_version, loader_build, ctx.limit, ctx.username
		);

		let vers = ctx.dirs.vers_dir();
		let ver_path = vers.join(format!("fabric-{}", ver.version.clone()));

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
			opt_loader_version: ctx.opt_loader_version,
		};

		vanilla.install(ctx.clone()).await;

		let parsed_json = fabric_like::down(
			ctx.mp,
			loader,
			&ver,
			ver_path.clone(),
			Fabric::intermediary_versions(),
			Fabric::maven(),
			Fabric::maven(),
			Fabric::id()
		).await;

		let _ = fs::remove_dir_all(ver_path.join("libs").join("META-INF"));

		let asm = ver_path
			.join("libs")
			.join("org")
			.join("ow2")
			.join("asm")
			.join("asm");
		let entries = fs::read_dir(&asm)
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
				let _ = fs::remove_dir_all(asm.join(Path::new(&dir_name)));
			}
		} else {
			println!("no numeric-named directories found.");
		}

		self.ver_dir = Some(ver_path);
		self.main_class = parsed_json.mainClass.client;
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
