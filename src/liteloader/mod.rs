use std::{fs, path::Path};

use indicatif::MultiProgress;

use crate::app::{McCtx, McLaunchCtx, McLoader};
use crate::liteloader::schema::Liteloader;
use crate::maven::MavenMetadataRoot;
use crate::util;
use crate::vanilla::MOJANG_LIBS;
use crate::vanilla::schema::{Vanilla, VanillaVersionJson};
use crate::version::{LiteLoaderLibrary, LiteLoaderVersions};

pub mod schema;

const MAVEN_CENTRAL: &str = "https://repo1.maven.org/maven2";

impl<'a> McLoader<'a> for Liteloader {
	async fn install(&mut self, ctx: &'a McCtx<'a>) {
		let versions_json_text = util::download_text_no_save_async(
			ctx.mp,
			&Liteloader::game_versions(),
			"downloaded liteloader versions json".to_owned(),
		)
		.await
		.expect("failed to download liteloader versions json");

		let versions_json: LiteLoaderVersions =
			serde_json::from_str(&versions_json_text).expect("failed to parse liteloader versions");
		let versions = versions_json.versions;

		let version = match ctx.opt_version {
			Some(v) => {
				if !versions.contains_key(v) {
					eprintln!("The version you provided doesn't exist");
					std::process::exit(-1);
				}
				v
			}
			None => {
				let mut best: Option<&str> = None;
				let mut best_parts: Vec<u64> = Vec::new();

				for key in versions.keys() {
					let parts: Vec<u64> = key.split('.').filter_map(|p| p.parse().ok()).collect();
					if parts > best_parts {
						best_parts = parts;
						best = Some(key);
					}
				}

				best.unwrap()
			}
		};

		println!("launching {}...", version);

		let vers = ctx.dirs.vers_dir();
		let ver_path = vers.join(format!("liteloader-{}", version));

		util::create_ver_dirs(&ver_path);

		let entry = versions.get(version).unwrap();
		let repo_url = &entry.repo.url;
		let libs_dir = ver_path.join("libs");

		let mut required_libs: Vec<&LiteLoaderLibrary> = Vec::new();
		{
			fn push<'b>(
				required_libs: &mut Vec<&'b LiteLoaderLibrary>,
				lib: &'b LiteLoaderLibrary,
			) {
				if !required_libs.iter().any(|l| l.name == lib.name) {
					required_libs.push(lib);
				}
			}

			if let Some(art) = &entry.artefacts
				&& let Some(tweaks) = art
					.liteloader
					.get("latest")
					.or_else(|| art.liteloader.values().next())
			{
				for lib in &tweaks.libraries {
					push(&mut required_libs, lib);
				}
			}

			if let Some(snap) = &entry.snapshots {
				for lib in &snap.libraries {
					push(&mut required_libs, lib);
				}
				if let Some(tweaks) = snap
					.liteloader
					.get("latest")
					.or_else(|| snap.liteloader.values().next())
				{
					for lib in &tweaks.libraries {
						push(&mut required_libs, lib);
					}
				}
			}
		}

		for &lib in &required_libs {
			download_library(ctx.mp, lib, repo_url, &libs_dir).await;
		}

		let ll_dir = libs_dir.join("com").join("mumfrey").join("liteloader");
		let _ = fs::create_dir_all(&ll_dir);

		if let Some(art) = &entry.artefacts {
			if let Some(tweaks) = art
				.liteloader
				.get("latest")
				.or_else(|| art.liteloader.values().next())
			{
				let url = format!(
					"{}com/mumfrey/liteloader/{}/{}",
					repo_url, version, tweaks.file
				);
				let dest = ll_dir.join(&tweaks.file);
				let _ = util::download_async(
					ctx.mp,
					&url,
					&dest,
					"downloaded liteloader jar".to_string(),
				)
				.await
				.expect("failed to download liteloader jar");
			}
		} else if let Some(snap) = &entry.snapshots
			&& let Some(tweaks) = snap
				.liteloader
				.get("latest")
				.or_else(|| snap.liteloader.values().next())
		{
			println!("{:#?}", tweaks.version);

			let url = resolve_snapshot_url(
				ctx.mp,
				repo_url,
				"com/mumfrey",
				"liteloader",
				&tweaks.version,
				Some("release"),
			)
			.await
			.expect("failed to resolve liteloader snapshot jar");

			let filename = url.rsplit('/').next().unwrap();
			let dest = ll_dir.join(filename);

			let _ =
				util::download_async(ctx.mp, &url, &dest, "downloaded liteloader jar".to_string())
					.await
					.expect("failed to download liteloader jar");
		}

		let mut vanilla = Vanilla::default();

		let ctx = McCtx {
			conf: ctx.conf,
			mp: ctx.mp,
			opt_version: Some(version),
			limit: ctx.limit,
			version_dir: Some(&ver_path),
			username: ctx.username,
			javaagent: ctx.javaagent,
			dirs: ctx.dirs,
			opt_loader_version: None,
			install_only: ctx.install_only
		};

		vanilla.install(&ctx).await;

		for poison in [
			"org/mcphackers",
			"org/ow2/asm/asm",
			"org/ow2/asm/asm-commons",
			"org/ow2/asm/asm-tree",
			"org/json/json/20230311",
		] {
			let _ = fs::remove_dir_all(libs_dir.join(poison));
		}

		let asm_all = libs_dir.join("org/ow2/asm/asm-all/5.2/asm-all-5.2.jar");
		if !asm_all.exists() {
			let _ = fs::create_dir_all(asm_all.parent().unwrap());
			let _ = util::download_async(
				ctx.mp,
				&format!("{}/org/ow2/asm/asm-all/5.2/asm-all-5.2.jar", MAVEN_CENTRAL),
				&asm_all,
				"downloaded asm-all 5.2".to_string(),
			)
			.await
			.expect("failed to download asm-all 5.2");
		}

		self.ver_dir = Some(ver_path);
		self.main_class = "net.minecraft.launchwrapper.Launch".to_string();
		self.java_exec = vanilla.java_exec;
	}

	fn launch(&self, ctx: McLaunchCtx) {
		let Some(ver_dir) = &self.ver_dir else {
			eprintln!(
				"launch called before install, version directory is not present; terminating.."
			);
			std::process::exit(-1);
		};

		let text =
			fs::read_to_string(ver_dir.join("version.json")).expect("failed to read version.json");
		let json: VanillaVersionJson =
			serde_json::from_str(&text).expect("failed to parse version json");

		let mut vanilla = Vanilla::new(
			Some(json),
			Some(ver_dir.clone()),
			self.main_class.clone(),
			true,
		);

		vanilla.java_exec = self.java_exec.clone();

		vanilla.launch(ctx);
	}

	fn game_versions() -> String {
		"https://dl.liteloader.com/versions/versions.json".to_string()
	}

	fn id() -> String {
		"liteloader".to_string()
	}

	fn maven() -> String {
		"http://repo.liteloader.com".to_string()
	}
}

async fn url_ok(url: &str) -> bool {
	match reqwest::get(url).await {
		Ok(resp) => resp.status().is_success(),
		Err(_) => false,
	}
}

async fn resolve_snapshot_url(
	mp: &MultiProgress,
	base: &str,
	group_path: &str,
	artifact: &str,
	version: &str,
	classifier: Option<&str>,
) -> Option<String> {
	let base = base.trim_end_matches('/');
	let metadata_url = format!(
		"{}/{}/{}/{}/maven-metadata.xml",
		base, group_path, artifact, version
	);

	if !url_ok(&metadata_url).await {
		return None;
	}

	let text = util::download_text_no_save_async(
		mp,
		&metadata_url,
		format!("Snapshot metadata {}", artifact),
	)
	.await
	.ok()?;
	let meta: MavenMetadataRoot = serde_xml_rs::from_str(&text).ok()?;
	let snapshot = &meta.versioning.snapshot.unwrap();
	let base_ver = version.trim_end_matches("-SNAPSHOT");

	let classifier = classifier.map(|c| format!("-{}", c)).unwrap_or_default();

	Some(format!(
		"{}/{}/{}/{}/{}-{}-{}-{}{}.jar",
		base,
		group_path,
		artifact,
		version,
		artifact,
		base_ver,
		snapshot.timestamp,
		snapshot.buildNumber,
		classifier
	))
}

async fn download_library(
	mp: &MultiProgress,
	lib: &LiteLoaderLibrary,
	repo_url: &str,
	libs_dir: &Path,
) {
	let parts: Vec<&str> = lib.name.split(':').collect();
	if parts.len() != 3 {
		eprintln!("Skipping unrecognized liteloader library: {}", lib.name);
		return;
	}

	let (group, artifact, version) = (parts[0], parts[1], parts[2]);
	let group_path = group.replace('.', "/");
	let dest = libs_dir
		.join(&group_path)
		.join(artifact)
		.join(version)
		.join(format!("{}-{}.jar", artifact, version));

	//if lib.name.starts_with("net.minecraft:launchwrapper:") {
	//    util::download_mcphackers_launchwrapper(mp, libs_dir).await;
	//    return;
	//}

	if dest.exists() {
		return;
	}
	let _ = fs::create_dir_all(dest.parent().unwrap());

	let mut bases: Vec<String> = Vec::new();
	if let Some(url) = &lib.url {
		bases.push(url.trim_end_matches('/').to_string());
	}
	if group == "net.minecraft" && artifact == "launchwrapper" {
		bases.push(MOJANG_LIBS.to_string());
	}
	bases.push(Liteloader::maven());
	bases.push(MAVEN_CENTRAL.to_string());
	bases.push(repo_url.trim_end_matches('/').to_string());

	let mut seen: Vec<String> = Vec::new();
	bases.retain(|b| {
		if seen.contains(b) {
			false
		} else {
			seen.push(b.clone());
			true
		}
	});

	for base in bases {
		let url = if version.ends_with("-SNAPSHOT") {
			match resolve_snapshot_url(mp, &base, &group_path, artifact, version, None).await {
				Some(url) => url,
				None => continue,
			}
		} else {
			format!(
				"{}/{}/{}/{}/{}-{}.jar",
				base, group_path, artifact, version, artifact, version
			)
		};

		if !url_ok(&url).await {
			continue;
		}

		match util::download_async(mp, &url, &dest, format!("downloaded {}", lib.name)).await {
			Ok(bytes) if !bytes.is_empty() => {
				println!("downloaded liteloader library {}", lib.name);
				return;
			}
			_ => {
				let _ = fs::remove_file(&dest);
			}
		}
	}

	eprintln!("failed to download liteloader library {}", lib.name);
}
