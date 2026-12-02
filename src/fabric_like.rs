use std::path::{Path, PathBuf};

use indicatif::MultiProgress;

use crate::{app::{McLaunchCtx, McLoader as _}, dbg_dev, fabric::schema::{FabricIntermediaryVersion, FabricVersion}, util, vanilla::schema::{Vanilla, VanillaVersionJson}, version};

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

pub async fn intermediary(mp: &MultiProgress, version: &FabricVersion, ver: PathBuf, intermediary_versions: String, maven: String) {
	if ver.join("inter.jar").exists() {
		return;
	}

	let intermediary_versions_text = util::download_text_no_save_async(
		mp,
		&intermediary_versions,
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
	let maven_path_with_domain = format!("{}{}", maven, maven_path);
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

