use std::{fs, path::Path};

use indicatif::MultiProgress;

use crate::{
	app::{McCtx, McLaunchCtx, McLoader},
	maven::{MavenMetadataRoot, MavenPomDependency, MavenPomProject},
	rift::schema::Rift,
	util::{self, download_mcphackers_launchwrapper},
	vanilla::schema::{Vanilla, VanillaVersionJson},
	version,
};

pub mod schema;

const MAVEN_CENTRAL: &str = "https://repo1.maven.org/maven2";
const RIFT_MAVEN2: &str = "https://web.archive.org/web/20210617061739/https://dimdev.org/maven";

pub fn get_ver(versions: Vec<String>, version: String) -> String {
	let mut found = String::new();

	versions.iter().any(|ver| {
		found = ver.clone();

		ver == &version
	});

	found
}

impl Rift {
	async fn download_dep(mp: &MultiProgress, dep: &MavenPomDependency, libs_dir: &Path) {
		let coord = dep.coord();
		let path = version::maven_to_path(coord.clone());

		if dep.group_id == "net.minecraft" && dep.artifact_id == "launchwrapper" {
			download_mcphackers_launchwrapper(mp, libs_dir).await;
			return;
		}

		let url = if dep.group_id == "org.dimdev" {
			format!("{}/{}", RIFT_MAVEN2, path)
		} else {
			format!("{}/{}", MAVEN_CENTRAL, path)
		};

		let out = &libs_dir.join(path.replace("/", std::path::MAIN_SEPARATOR_STR));

		println!("{:?}", out);

		let _ = std::fs::create_dir_all(out.parent().unwrap());

		let _ = util::download_async(mp, &url, out, format!("downloaded {}", coord))
			.await
			.unwrap_or_else(|e| {
				eprintln!("error while downloading dependency {}: {}", coord, e);
				std::process::exit(-1);
			});
	}
}

impl<'a> McLoader<'a> for Rift {
	async fn install(&mut self, ctx: McCtx<'a>) {
		let meta_txt = util::download_text_no_save_async(
			ctx.mp,
			&Self::loader_versions(),
			"acquired maven-metadata.xml".to_string(),
		)
		.await
		.expect("failed to download rift maven-metadata.xml");

		let meta: MavenMetadataRoot = match serde_xml_rs::from_str(&meta_txt) {
			Ok(meta) => meta,
			Err(e) => {
				eprintln!("failed to parse maven-metadata.xml: {}", e);
				std::process::exit(-1);
			}
		};

		let versions = meta
			.versioning
			.versions
			.expect("rift maven-metadata.xml has no versions")
			.version;

		let ver = if let Some(version) = ctx.opt_version {
			get_ver(versions.clone(), version)
		} else {
			versions.last().unwrap().clone()
		};

		if ver.is_empty() {
			eprintln!("requested Rift version was not found");
			std::process::exit(-1);
		}

		let base_url = format!("{}/com/github/chocohead/rift/{}", Self::maven(), ver);
		let pom_url = format!("{}/rift-{}.pom", base_url, ver);
		let jar_url = format!("{}/rift-{}.jar", base_url, ver);

		let pom_txt =
			util::download_text_no_save_async(ctx.mp, &pom_url, "acquired pom".to_string())
				.await
				.expect("failed to download rift pom");

		println!("{:#?}", pom_txt);

		let pom: MavenPomProject = match serde_xml_rs::from_str(&pom_txt) {
			Ok(pom) => pom,
			Err(e) => {
				eprintln!("failed to parse {}: {}", pom_url, e);
				std::process::exit(-1);
			}
		};

		let vers = ctx.dirs.vers_dir.clone();
		let ver_path = vers.join(format!("rift-{}", ver));
		let lib_path = ver_path.join("libs");
		let jar_path = ver_path.join("rift.jar");

		util::create_ver_dirs(ver_path.clone());

		for dep in pom.dependencies.dependency {
			Self::download_dep(ctx.mp, &dep, &lib_path).await;
		}

		match util::download_async(
			ctx.mp,
			&jar_url,
			&jar_path,
			"downloaded rift.jar".to_string(),
		)
		.await
		{
			Ok(_) => {}
			Err(e) => {
				eprintln!("failed to download rift.jar: {}", e);
				std::process::exit(-1);
			}
		};

		self.ver_dir = Some(ver_path.clone());
		self.main_class = "net.minecraft.launchwrapper.Launch".to_string();

		let mut vanilla = Vanilla::default();

		// TODO: 1.13.1 and 1.13.2
		let v_ctx = McCtx {
			conf: ctx.conf,
			dirs: ctx.dirs,
			mp: ctx.mp,
			opt_version: Some("1.13".to_string()),
			opt_loader_version: None,
			limit: ctx.limit,
			version_dir: Some(&ver_path),
			username: ctx.username,
			javaagent: false,
		};

		vanilla.install(v_ctx).await;
	}

	fn launch(&self, ctx: McLaunchCtx) {
		let Some(ver_dir) = &self.ver_dir else {
			eprintln!(
				"launch called before install, version directory is not present; terminating.."
			);
			std::process::exit(-1);
		};

		let mut ctx = ctx.clone();

		ctx.extra_classpath.push(ver_dir.join("rift.jar"));

		let text =
			fs::read_to_string(ver_dir.join("version.json")).expect("Failed to read version.json");
		let json: VanillaVersionJson =
			serde_json::from_str(&text).expect("Failed to parse version json");

		Vanilla {
			json: Some(json),
			ver_dir: Some(ver_dir.clone()),
			main_class: self.main_class.clone(),
			retain_asm_all: true,
		}
		.launch(ctx);
	}

	fn game_versions() -> String {
		"".to_string()
	}

	fn maven() -> String {
		"https://jitpack.io".to_string()
	}

	fn loader_versions() -> String {
		format!(
			"{}/com/github/Chocohead/Rift/maven-metadata.xml",
			Rift::maven()
		)
	}

	fn id() -> String {
		"rift".to_string()
	}
}
