use std::{fs, path::Path};

use color_print::ceprintln;
use indicatif::MultiProgress;

use crate::{
	app::{McCtx, McLaunchCtx, McLoader},
	maven::{MavenMetadataRoot, MavenPomDependency, MavenPomProject},
	rift::schema::Rift,
	util,
	vanilla::{
		MOJANG_LIBS,
		schema::{Vanilla, VanillaVersionJson},
	},
	version,
};

pub mod schema;

const MAVEN_CENTRAL: &str = "https://repo1.maven.org/maven2";
const RIFT_MAVEN2: &str = "https://web.archive.org/web/20210617061739/https://dimdev.org/maven";

pub fn get_ver<'a>(versions: &'a [String], version: &'a str) -> &'a str {
	versions
		.iter()
		.find(|&ver| ver == version)
		.unwrap_or_else(|| {
			ceprintln!("<r>version {} not found, terminating...</>", version);
			std::process::exit(-1);
		})
		.as_str()
}

impl Rift {
	async fn download_dep(mp: &MultiProgress, dep: &MavenPomDependency, libs_dir: &Path) {
		let coord = dep.coord();
		let path = version::maven_to_path(&coord);

		let url = if dep.group_id == "org.dimdev" {
			format!("{}/{}", RIFT_MAVEN2, path)
		} else if dep.group_id == "net.minecraft" && dep.artifact_id == "launchwrapper" {
			format!("{}/{}", MOJANG_LIBS, path)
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
	async fn install(&mut self, ctx: &'a McCtx<'a>) {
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
			get_ver(&versions, version)
		} else {
			versions.last().unwrap()
		};

		let base_url = format!("{}/com/github/chocohead/rift/{}", Self::maven(), ver);
		let pom_url = format!("{}/rift-{}.pom", base_url, ver);
		let jar_url = format!("{}/rift-{}.jar", base_url, ver);

		let pom_txt =
			util::download_text_no_save_async(ctx.mp, &pom_url, "acquired pom".to_string())
				.await
				.expect("failed to download rift pom");

		println!("{:#?}", pom_txt);

		let mut pom: MavenPomProject = match serde_xml_rs::from_str(&pom_txt) {
			Ok(pom) => pom,
			Err(e) => {
				eprintln!("failed to parse {}: {}", pom_url, e);
				std::process::exit(-1);
			}
		};

		let vers = ctx.dirs.vers_dir();
		let ver_path = vers.join(format!("rift-{}", ver));
		let lib_path = ver_path.join("libs");
		let jar_path = ver_path.join("rift.jar");

		util::create_ver_dirs(&ver_path);

		pom.dependencies.dependency.push(MavenPomDependency {
			group_id: "org.ow2.asm".to_string(),
			artifact_id: "asm-tree".to_string(),
			version: "6.2".to_string(),
		});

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

		self.main_class = "net.minecraft.launchwrapper.Launch".to_string();

		let mut vanilla = Vanilla::default();

		// TODO: 1.13.1 and 1.13.2
		let ctx = McCtx {
			conf: ctx.conf,
			dirs: ctx.dirs,
			mp: ctx.mp,
			opt_version: Some("1.13"),
			opt_loader_version: None,
			limit: ctx.limit,
			version_dir: Some(&ver_path),
			username: ctx.username,
			javaagent: false,
			install_only: ctx.install_only,
		};

		vanilla.install(&ctx).await;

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

		let mut ctx = ctx;

		ctx.extra_classpath.push(ver_dir.join("rift.jar"));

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
