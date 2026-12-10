use crate::{fabric_like, state};

use crate::{
	app::{McCtx, McLaunchCtx, McLoader},
	babric::schema::Babric,
	fabric::{
		get_ver,
		schema::{Fabric, FabricLoaderVersion, FabricVersion},
	},
	mem,
	vanilla::schema::Vanilla,
};

pub mod schema;

impl<'a> McLoader<'a> for Babric {
	async fn install(&mut self, ctx: &'a McCtx<'a>) {
		let state = state::LauncherState::get();

		mem::check_if_valid(ctx.limit);

		let versions = state
			.http
			.json::<Vec<FabricVersion>>(&Babric::game_versions(), "downloaded fabric game versions json")
			.await
			.expect("failed to download fabric game versions json");

		let ver = if let Some(version) = ctx.opt_version {
			get_ver(versions, version)
		} else {
			versions.into_iter().next().unwrap()
		};

		let loader_versions = state
			.http
			.json::<Vec<FabricLoaderVersion>>(&Babric::loader_versions(), "downloaded loader versions json")
			.await
			.expect("failed to download loader versions Json");

		let loader = if let Some(ver_str) = ctx.opt_loader_version {
			&loader_versions
				.into_iter()
				.find(|v| v.version == ver_str)
				.expect("Loader version not found")
		} else {
			loader_versions.first().expect("No loader versions found")
		};

		let (loader_version, loader_build) = (loader.version.as_str(), loader.build);

		println!(
			"launching babric {}-{} build {} with memory limit {} and username {}",
			ver.version, loader_version, loader_build, ctx.limit, ctx.username
		);

		let vers = state.dirs.vers_dir();
		let ver_path = vers.join(format!("babric-{}", ver.version));
		let dirs = state.dirs.clone().with_version_dir(&ver_path);

		let mut vanilla = Vanilla::default();

		let ctx = McCtx {
			opt_version: Some(&ver.version),
			limit: ctx.limit,
			version_dir: Some(&ver_path),
			username: ctx.username,
			javaagent: ctx.javaagent,
			opt_loader_version: None,
			install_only: ctx.install_only,
		};

		vanilla.install(&ctx).await;

		let parsed_json = fabric_like::down::<Babric>(loader, &ver, &ver_path).await;

		tokio::fs::remove_dir_all(dirs.libs_dir().join("META-INF"))
			.await
			.unwrap_or_default();

		self.main_class = parsed_json.main_class.client;
		self.ver_dir = Some(ver_path.to_path_buf());
		self.java_exec = vanilla.java_exec;
	}

	fn launch(&self, ctx: McLaunchCtx) {
		let Some(ver_dir) = &self.ver_dir else {
			eprintln!("launch called before install, version directory is not present; terminating..");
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
