use std::fs;
use crate::fabric_like;


use crate::{
	app::{McCtx, McLaunchCtx, McLoader}, babric::schema::Babric, fabric::{
		get_ver, schema::{
			Fabric, FabricLoaderVersion, FabricVersion,
		},
	}, mem, util, vanilla::schema::Vanilla,
};

pub mod schema;

impl<'a> McLoader<'a> for Babric {
	async fn install(&mut self, ctx: McCtx<'a>) {
		let game_versions = util::download_text_no_save_async(
			ctx.mp,
			&Babric::game_versions(),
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
			util::download_text_no_save_async(ctx.mp, &Babric::loader_versions(), "".to_string())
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
			"launching babric {}-{} build {} with memory limit {} and username {}",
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
			install_only: ctx.install_only
		};

		vanilla.install(ctx.clone()).await;

		let parsed_json = fabric_like::down::<Babric>(
			ctx.mp,
			loader,
			&ver,
			&ver_path
		).await;

		let _ = fs::remove_dir_all(ver_path.join("libs").join("META-INF"));

		self.main_class = parsed_json.main_class.client;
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

	fn intermediary_maven() -> String {
		"https://maven.glass-launcher.net/babric/".to_string()
	}

	fn maven() -> String {
		Fabric::maven()
	}
}
