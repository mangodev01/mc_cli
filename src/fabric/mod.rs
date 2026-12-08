use color_print::ceprintln;

use crate::app::{McCtx, McLaunchCtx, McLoader};
use crate::fabric_like;

use crate::fabric::schema::{
	Fabric, FabricLoaderVersion, FabricVersion,
};
use crate::vanilla::schema::Vanilla;
use crate::{mem, util};

pub mod schema;

pub fn get_ver(versions: Vec<FabricVersion>, version: &str) -> FabricVersion {
	let mut found = false;
	let mut ver = FabricVersion {
		version: "".to_string(),
	};

	versions.into_iter().any(|cur| {
		found = cur.version == version;

		ver = cur;

		found
	});

	if !found {
		ceprintln!("<r>version {} not found, terminating...</>", version);
		std::process::exit(-1);
	}

	ver
}

impl<'a> McLoader<'a> for schema::Fabric {
	async fn install(&mut self, ctx: &'a McCtx<'a>) {
		mem::check_if_valid(ctx.limit);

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
			versions.into_iter().next().unwrap()
		};

		let loader_versions_json =
			util::download_text_no_save_async(ctx.mp, &Fabric::loader_versions(), "".to_string())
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

		println!(
			"launching fabric {}-{} build {} with memory limit {} and username {}",
			ver.version, loader_version, loader_build, ctx.limit, ctx.username
		);

		let vers = ctx.dirs.vers_dir();
		let ver_path = vers.join(format!("fabric-{}", ver.version));

		util::create_ver_dirs(&ver_path);

		let mut vanilla = Vanilla::default();

		let ctx = McCtx {
			conf: ctx.conf,
			mp: ctx.mp,
			opt_version: Some(&ver.version),
			limit: ctx.limit,
			version_dir: Some(&ver_path),
			username: ctx.username,
			javaagent: ctx.javaagent,
			dirs: ctx.dirs,
			opt_loader_version: ctx.opt_loader_version,
			install_only: ctx.install_only
		};

		vanilla.install(&ctx).await;

		let parsed_json = fabric_like::down::<Fabric>(
			ctx.mp,
			loader,
			&ver,
			&ver_path
		).await;

		fabric_like::after_down(&ver_path).await;

		self.ver_dir = Some(ver_path);
		self.main_class = parsed_json.main_class.client;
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
