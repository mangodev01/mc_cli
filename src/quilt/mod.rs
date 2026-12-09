use crate::{fabric_like, state};

use crate::{
	app::{McCtx, McLaunchCtx, McLoader},
	fabric::{
		self,
		schema::{Fabric, FabricLoaderVersion, FabricVersion},
	},
	mem,
	quilt::schema::Quilt,
	util,
	vanilla::schema::Vanilla,
};

pub mod schema;

impl<'a> McLoader<'a> for schema::Quilt {
	async fn install(&mut self, ctx: &'a McCtx<'a>) {
		let state = state::LauncherState::get();

		mem::check_if_valid(ctx.limit);

		let game_versions = state
			.http
			.get(&Self::game_versions(), "downloaded fabric game versions json")
			.await
			.expect("failed to download fabric game versions json");

		let versions: Vec<FabricVersion> =
			serde_json::from_str(game_versions.as_str()).expect("failed to parse fabric game versions Json");
		let ver = if let Some(version) = ctx.opt_version {
			fabric::get_ver(versions, version)
		} else {
			versions.into_iter().next().unwrap()
		};

		let loader_versions_json = state
			.http
			.get(&Self::loader_versions(), "downloaded loader versions json")
			.await
			.expect("failed to download loader versions Json");

		let loader_versions: Vec<FabricLoaderVersion> =
			serde_json::from_str(&loader_versions_json).expect("failed to parse fabric loader versions Json");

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
			"launching quilt {}-{} build {} with memory limit {} and username {}",
			ver.version, loader_version, loader_build, ctx.limit, ctx.username
		);

		let vers = state.dirs.vers_dir();
		let ver_path = vers.join(format!("quilt-{}", ver.version));

		util::create_ver_dirs(&ver_path);

		let mut vanilla = Vanilla::default();

		let ctx = McCtx {
			opt_version: Some(&ver.version),
			opt_loader_version: None,
			limit: ctx.limit,
			version_dir: Some(&ver_path),
			username: ctx.username,
			javaagent: ctx.javaagent,
			install_only: ctx.install_only,
		};

		vanilla.install(&ctx).await;

		// uh what the hell did i even mean when i wrote this comment? im so confused
		// TODO: make it an option
		let parsed_json = fabric_like::down::<Quilt>(loader, &ver, &ver_path).await;

		fabric_like::after_down(&ver_path).await;

		self.main_class = parsed_json.main_class.client;
		self.ver_dir = Some(ver_path);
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

	fn intermediary_maven() -> String {
		Fabric::maven()
	}

	fn maven() -> String {
		"https://maven.quiltmc.org/repository/release/".to_string()
	}
}
