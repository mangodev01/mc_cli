mod schema;

pub use schema::*;

use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
};

use color_print::{ceprintln, cprintln};

use crate::{fs, state};

async fn fetch_java_index() -> Result<schema::VanillaAllJavaVersions, Box<dyn std::error::Error>> {
	let state = state::LauncherState::get();
	let all_txt = state
		.http
		.get(schema::JAVA_RUNTIME_INDEX_URL, "downloaded java runtime index json")
		.await?;

	let mut all_de = serde_json::Deserializer::from_str(&all_txt);

	// hack :)
	Ok(serde_path_to_error::deserialize::<_, schema::VanillaAllJavaVersions>(
		&mut all_de,
	)?)
}

async fn all_java(comp: &Option<JavaComponent>) {
	let index = fetch_java_index().await.expect("failed to fetch java version index");
	let Some(ref mut platform) = index.platform() else {
		ceprintln!("<r>no java versions for your current platform are available</>");
		return;
	};

	let mut all = platform.clone().all();

	if let Some(comp) = comp {
		all.retain(|k, _| k == &comp.to_string());
	}

	for (comp, mut vers) in all {
		vers.sort_by(|a, b| a.version.name.cmp(&b.version.name));

		cprintln!("<y,bold>{}</>", comp);

		for ver in vers {
			cprintln!("<dim>></> <c>{}</>", ver.version.name);
		}

		println!()
	}
}

pub fn get_java_from_home(home: &Path) -> PathBuf {
	cfg_select! {
		target_os = "macos" => home.join("jre.bundle").join("Contents").join("Home").join("bin").join("java"),
		target_os = "linux" => home.join("bin").join("java"),
		target_os = "windows" => home.join("bin").join("java.exe")
	}
}

async fn list_java() {
	let state = state::LauncherState::get();
	let java_dir = state.dirs.java_dir();

	let Ok(mut rd) = tokio::fs::read_dir(java_dir).await else {
		return;
	};

	let mut by_comp: BTreeMap<String, Vec<String>> = BTreeMap::new();

	while let Ok(Some(entry)) = rd.next_entry().await {
		let path = entry.path();

		if get_java_from_home(&path).is_file()
			&& let Some(java) = path
				.file_name()
				.map(|n| n.to_string_lossy())
				.and_then(|n| n.rsplit_once('-').map(|(c, v)| (c.to_owned(), v.to_owned())))
		{
			by_comp.entry(java.0).or_default().push(java.1);
		}
	}

	for (comp, mut vers) in by_comp {
		vers.sort();
		cprintln!("<y,bold>{}</>", comp);

		for ver in vers {
			cprintln!("<dim>></> <c>{ver}</>");
		}

		println!()
	}
}

async fn remove_java(version: &JavaVersion) {
	let state = state::LauncherState::get();
	let java_dir = state.dirs.java_dir().join(version.to_string());

	tokio::fs::remove_dir_all(java_dir)
		.await
		.expect("failed to remove java runtime");
}

async fn install_java(ver: &VanillaJavaVersion, java_version: &JavaVersion) -> Option<PathBuf> {
	println!("installing java {}", java_version);

	let state = state::LauncherState::get();
	let java_dir = state.dirs.java_dir().join(java_version.to_string());

	// skip download if already present
	if get_java_from_home(&java_dir).is_file() {
		cprintln!(
			"<g>java {} is already installed, using that one...</>",
			ver.version.name
		);
		return Some(java_dir);
	}

	tokio::fs::create_dir_all(&java_dir).await.unwrap_or_default();

	let mut links: Vec<(PathBuf, PathBuf)> = vec![];

	let manifest = match state
		.http
		.get(&ver.manifest.url, "downloading java version manifest")
		.await
	{
		Ok(manifest) => manifest,
		Err(e) => {
			ceprintln!("<r>failed to download vanilla java version manifest: {}</>", e);
			return None;
		}
	};

	if state.conf.downloads.verify_hashes && !fs::verify_sha1_txt(&manifest, &ver.manifest.sha1) {
		ceprintln!(
			"<y>java version manifest didn't match hash {}, using system java...</>",
			ver.manifest.sha1
		);
		return None;
	}

	let mut manifest_de = serde_json::Deserializer::from_str(&manifest);
	let manifest_res =
		serde_path_to_error::deserialize::<_, schema::ActualVanillaJavaVersionManifest>(&mut manifest_de);
	let manifest = match manifest_res {
		Ok(val) => val,
		Err(err) => panic!("err: {:#?}", err),
	};

	for (ref path, entry) in manifest.files {
		let dest = java_dir.join(path);

		if let schema::VanillaJavaVersionEntry::File { downloads, executable } = entry {
			let url = downloads.raw.url;

			tokio::fs::create_dir_all(dest.parent().unwrap())
				.await
				.unwrap_or_default();

			state
				.http
				.to(&dest)
				.get_bytes(url, &format!("downloading java file {}", path))
				.await
				.inspect_err(|e| ceprintln!("failed to download $JAVA_HOME/{}: {e}", path))
				.ok()?;

			let sha1 = downloads.raw.sha1;

			if state.conf.downloads.verify_hashes && !fs::verify_sha1(&dest, &sha1).await {
				ceprintln!(
					"<y>file {} didn't match hash {}, using system java...</>",
					dest.to_string_lossy(),
					sha1
				);
				return None;
			}

			if executable && let Err(e) = fs::chmod_plus_x(&dest).await {
				ceprintln!(
					"<y>failed to change permissions for file {}: {}</>",
					dest.to_string_lossy(),
					e
				);
			}
		} else if let schema::VanillaJavaVersionEntry::Link { target } = entry {
			let link = dest.join(target);
			links.push((dest, link));
		}
	}

	for (dest, target) in links {
		tokio::fs::create_dir_all(dest.parent().unwrap())
			.await
			.unwrap_or_default();

		if let Err(e) = fs::symlink(&target, &dest) {
			ceprintln!(
				"<y>failed to link {} to {}: {}</>",
				dest.to_string_lossy(),
				target.to_string_lossy(),
				e
			);
		}
	}

	Some(java_dir)
}

/// fetch java, returns the JAVA_HOME of the installed java runtime
pub async fn fetch_java(java_version: &JavaVersion) -> Option<PathBuf> {
	let all = fetch_java_index()
		.await
		.inspect_err(|e| ceprintln!("<r>failed to download java runtime index json: {}</>", e))
		.ok()?;

	if let Some(vers) = all.platform()
		&& let Some(ver) = vers.get(java_version)
	{
		install_java(ver, java_version).await
	} else {
		None
	}
}
