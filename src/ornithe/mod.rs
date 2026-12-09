use std::path::Path;

use crate::{fabric_like, state};

use crate::{
	app::{McCtx, McLaunchCtx, McLoader},
	fabric::{
		get_ver,
		schema::{Fabric, FabricLib, FabricLoaderVersion, FabricVersion},
	},
	mem,
	ornithe::schema::Ornithe,
	util,
	vanilla::schema::Vanilla,
	version,
};

pub mod schema;

async fn download_libraries(version: &str, ver_path: &Path) {
	let state = state::LauncherState::get();
	let url = format!("https://meta.ornithemc.net/v3/versions/gen2/libraries/{version}");
	let libraries_json = state
		.http
		.get(&url, "downloaded ornithe libraries json")
		.await
		.expect("failed to download ornithe libraries json");
	let libraries: Vec<FabricLib> =
		serde_json::from_str(&libraries_json).expect("failed to parse ornithe libraries json");

	for lib in libraries {
		let path_from_maven = version::maven_to_path(&lib.name);
		let lib_path = ver_path.join("libs").join(&path_from_maven);

		if lib_path.exists() {
			continue;
		}

		tokio::fs::create_dir_all(lib_path.parent().unwrap())
			.await
			.unwrap_or_default();

		let lib_url = format!("{}{}", lib.url, path_from_maven);
		state
			.http
			.to(&lib_path)
			.get_bytes(&lib_url, &format!("downloaded {}", lib.name))
			.await
			.expect("failed to download ornithe library");
	}
}

impl<'a> McLoader<'a> for Ornithe {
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
			get_ver(versions, version)
		} else {
			versions.into_iter().next().unwrap()
		};

		let loader_versions_json = state
			.http
			.get(&Self::loader_versions(), "downloaded loader versions json")
			.await
			.expect("failed to download loader versions json");
		let loader_versions: Vec<FabricLoaderVersion> =
			serde_json::from_str(&loader_versions_json).expect("failed to parse fabric loader versions json");
		let loader = if let Some(ver_str) = ctx.opt_loader_version {
			&loader_versions
				.into_iter()
				.find(|v| v.version == ver_str)
				.expect("loader version not found")
		} else {
			loader_versions.first().expect("no loader versions found")
		};

		let (loader_version, loader_build) = (loader.version.as_str(), loader.build);

		println!(
			"launching ornithe {}-{} build {} with memory limit {} and username {}",
			ver.version, loader_version, loader_build, ctx.limit, ctx.username
		);

		let vers = state.dirs.vers_dir();
		let ver_path = vers.join(format!("ornithe-{}", ver.version));

		util::create_ver_dirs(&ver_path);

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

		let parsed_json = fabric_like::down::<Ornithe>(loader, &ver, &ver_path).await;

		download_libraries(&ver.version, &ver_path).await;
		fabric_like::after_down(&ver_path).await;

		self.ver_dir = Some(ver_path);
		self.main_class = parsed_json.main_class.client;
		self.java_exec = vanilla.java_exec;
		self.jvm_args = vec![
			"-Dfabric.fixPackageAccess=true".to_string(),
			format!("-Dfabric.gameVersion={}", ver.version),
		];
	}

	fn launch(&self, ctx: McLaunchCtx) {
		let Some(ver_dir) = &self.ver_dir else {
			eprintln!("launch called before install, version directory is not present; terminating..");
			std::process::exit(-1);
		};

		let mut ctx = ctx;
		ctx.extra_jvm_args = self.jvm_args.clone();
		fabric_like::launch(ver_dir, &self.main_class, &self.java_exec, ctx);
	}

	fn game_versions() -> String {
		"https://meta.ornithemc.net/v3/versions/gen2/game".to_string()
	}

	fn id() -> String {
		"ornithe".to_string()
	}

	fn loader_versions() -> String {
		"https://meta.ornithemc.net/v3/versions/gen2/fabric-loader".to_string()
	}

	fn intermediary_versions() -> String {
		"https://meta.ornithemc.net/v3/versions/gen2/intermediary".to_string()
	}

	fn intermediary_maven() -> String {
		"https://maven.ornithemc.net/releases/".to_string()
	}

	fn maven() -> String {
		Fabric::maven()
	}
}
