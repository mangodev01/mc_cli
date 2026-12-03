use std::path::Path;
use crate::fabric_like;


use crate::{
	app::{McCtx, McLaunchCtx, McLoader},
	fabric::{
		self,
		schema::{
			Fabric, FabricLoaderVersion, FabricVersion,
		},
	},
	mem,
	quilt::schema::Quilt,
	util,
	vanilla::schema::Vanilla,
};

pub mod schema;

impl<'a> McLoader<'a> for schema::Quilt {
	async fn install(&mut self, ctx: McCtx<'a>) {
		let game_versions = util::download_text_no_save_async(
			ctx.mp,
			&Self::game_versions(),
			"downloaded fabric game versions json".to_string(),
		)
		.await
		.expect("failed to download fabric game versions json");

		let versions: Vec<FabricVersion> = serde_json::from_str(game_versions.as_str())
			.expect("failed to parse fabric game versions JSON");
		let ver = if let Some(version) = ctx.opt_version {
			fabric::get_ver(versions, version)
		} else {
			versions.first().unwrap().clone()
		};

		let loader_versions_json =
			util::download_text_no_save_async(ctx.mp, &Self::loader_versions(), "".to_string())
				.await
				.expect("failed to download loader versions JSON");
		let loader_versions: Vec<FabricLoaderVersion> = serde_json::from_str(&loader_versions_json)
			.expect("failed to parse fabric loader versions JSON");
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
			eprintln!("memory limit exceeds the max");
			std::process::exit(-1);
		}

		println!(
			"Launching quilt {}-{} build {} with memory limit {} and username {}",
			ver.version, loader_version, loader_build, ctx.limit, ctx.username
		);

		let vers = ctx.dirs.vers_dir();
		let ver_path = vers.join(format!("quilt-{}", ver.version.clone()));

		util::create_ver_dirs(ver_path.clone());

		let mut vanilla = Vanilla::default();

		let ctx = McCtx {
			conf: ctx.conf,
			mp: ctx.mp,
			opt_version: Some(ver.version.clone()),
			opt_loader_version: None,
			limit: ctx.limit,
			version_dir: Some(&ver_path),
			username: ctx.username,
			javaagent: ctx.javaagent,
			dirs: ctx.dirs,
		};

		vanilla.install(ctx.clone()).await;

		// TODO: make it an option
		let parsed_json = fabric_like::down(
			ctx.mp,
			loader,
			&ver,
			ver_path.clone(),
			Quilt::intermediary_versions(),
			Fabric::maven(),
			format!("{}repository/release/", Quilt::maven()),
			Quilt::id()
		).await;

		let _ = std::fs::remove_dir_all(ver_path.join("libs").join("META-INF"));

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

		self.main_class = parsed_json.mainClass.client;
		self.ver_dir = Some(ver_path);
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
		"https://meta.quiltmc.org/v3/versions/game".to_string()
	}

	fn id() -> String {
		"quilt".to_string()
	}

	fn loader_versions() -> String {
		"https://meta.quiltmc.org/v3/versions/loader".to_string()
	}

	fn intermediary_versions() -> String {
		"https://meta.quiltmc.org/v3/versions/intermediary".to_string()
	}

	fn maven() -> String {
		"https://maven.quiltmc.org/".to_string()
	}
}
