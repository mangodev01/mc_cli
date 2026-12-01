use color_print::ceprintln;
use jars::JarOptionBuilder;
use std::{
	collections::HashMap,
	io::{BufRead, BufReader},
	path::{Path, PathBuf},
	process::{Command, Stdio},
	sync::Arc,
};
use crate::fs;
use tokio::sync::Semaphore;
use uuid::Uuid;

use crate::{
	app::{McCtx, McLaunchCtx, McLoader}, assets::AssetIndexJson, mem, util, vanilla::schema::{ActualVanillaJavaVersionManifest, Vanilla, VanillaAllJavaVersions, VanillaJavaVersionEntry, VanillaVersionJson},
};

pub mod schema;

const MAX_CONCURRENT_DOWNLOADS: i32 = 8;

impl<'a> Vanilla {
	pub fn new(
		json: Option<VanillaVersionJson>,
		ver_dir: Option<PathBuf>,
		main_class: String,
		retain_asm_all: bool,
	) -> Self {
		Self {
			json,
			ver_dir,
			main_class,
			java_exec: "java".to_string(),
			retain_asm_all,
		}
	}

	pub async fn fetch_libs(
		&self,
		ctx: McCtx<'a>,
		version_json: VanillaVersionJson,
		libs: PathBuf,
	) {
		let lib_semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT_DOWNLOADS as usize));

		let mut download_tasks = Vec::new();

		for lib in &version_json.libraries {
			if lib.name.starts_with("net.minecraft:launchwrapper:") {
				util::download_mcphackers_launchwrapper(ctx.mp, &libs).await;
				continue;
			}

			let should_download = if let Some(rules) = &lib.rules {
				rules.iter().any(schema::matches_os_rule)
			} else {
				true
			};

			let name = lib.name.clone();

			if should_download && let Some(ref artifact) = lib.downloads.artifact {
				let path = Path::new(&artifact.path);
				let dir_path = libs.join(path.parent().unwrap());
				let download_path = libs.join(path);

				if download_path.is_file() {
					continue;
				}

				let url = artifact.url.clone();
				let sha1 = artifact.sha1.clone();
				let sem = Arc::clone(&lib_semaphore);
				let name = name.clone();
				let mp_clone = ctx.mp.clone();

				tokio::fs::create_dir_all(&dir_path)
					.await
					.unwrap_or_default();

				download_tasks.push(tokio::spawn(async move {
					let _permit = sem.acquire().await.unwrap();

					let file = util::download_async(
						&mp_clone,
						&url,
						&download_path,
						format!("Downloaded {}", name),
					)
					.await
					.expect("Failed to download library");

					if ctx.conf.downloads.verify_hashes {
						if !fs::verify_sha1(&download_path, &sha1).await {
							ceprintln!("<r>file {} didn't match hash {}</>", name, sha1);
							std::process::exit(-1);
						}
					}

					file
				}));
			}

			if let Some(classifiers) = &lib.downloads.classifiers {
				let needed = schema::classifiers_needed(classifiers);

				for needed_classifier in needed {
					let path = Path::new(&needed_classifier.path);
					let dir_path = libs.join(path.parent().unwrap());
					let download_path = libs.join(path);
					let url = needed_classifier.url.clone();
					let sha1 = needed_classifier.sha1.clone();
					let libs_clone = libs.to_path_buf();
					let extract = lib.extract.clone();
					let mp_clone = ctx.mp.clone();
					let name = name.clone();

					tokio::fs::create_dir_all(&dir_path)
						.await
						.unwrap_or_default();

					download_tasks.push(tokio::spawn(async move {
						let classifier_lib = util::download_async(
							&mp_clone,
							&url,
							&download_path,
							"Downloaded classifier lib".to_owned(),
						)
						.await
						.expect("Failed to download classifier lib");

						if ctx.conf.downloads.verify_hashes {
							if !fs::verify_sha1(&download_path, &sha1).await {
								ceprintln!("<r>file {} didn't match hash {}</>", name, sha1);
								std::process::exit(-1);
							}
						}

						if let Some(extract_info) = extract {
							let option = JarOptionBuilder::builder()
								.target(libs_clone.to_str().unwrap())
								.build();
							println!("lib: {:#?}", download_path);
							let jar = jars::jar(download_path, option)
								.expect("Failed to extract library jar file");

							for (file_path, content) in jar.files {
								let dir = if Path::new(&file_path).is_dir() {
									Path::new(&file_path)
								} else {
									Path::new(&file_path).parent().unwrap()
								};

								tokio::fs::create_dir_all(libs_clone.join(dir))
									.await
									.expect("Failed to create directory for extracted file");

								tokio::fs::write(libs_clone.join(&file_path), content)
									.await
									.unwrap_or_else(|_| {
										panic!("Failed to write extracted file {}", file_path)
									});
							}

							for excluded in extract_info.exclude {
								let _ = tokio::fs::remove_file(excluded).await;
							}
						}
						classifier_lib
					}));
				}
			}
		}

		// Wait for all downloads to complete
		futures_util::future::join_all(download_tasks).await;
	}

	/// fetch java, returns the JAVA_HOME of the installed java runtime
	pub async fn fetch_java(
		&self,
		ctx: McCtx<'a>,
		version_json: VanillaVersionJson,
	) -> Option<PathBuf> {
		let all_txt = match util::download_text_no_save_async(
			ctx.mp,
			schema::JAVA_RUNTIME_INDEX_URL,
			"downloaded java runtime index json".to_string(),
		)
		.await {
			Ok(txt) => txt,
			Err(e) => {
				ceprintln!("<r>failed to download java runtime index json: {}</>", e);
				return None;
			}
		};

		let mut all_de = serde_json::Deserializer::from_str(&all_txt);
		let all_res = serde_path_to_error::deserialize::<_, VanillaAllJavaVersions>(&mut all_de);
		let all = match all_res {
			Ok(val) => val,
			Err(err) => panic!("err: {:#?}", err),
		};

		if let Some(vers) = all.platform()
			&& let Some(ver) = vers.get(version_json.java_version)
		{
			println!(
				"installing java {} from {}",
				ver.version.name, ver.manifest.url
			);

            let java_dir = ctx.dirs.java_dir().join(ver.version.name.clone());

			// skip download if already present
			if java_dir.is_dir() {
				println!("java {} is already installed, using that one...", ver.version.name);
				return Some(java_dir);
			}

            tokio::fs::create_dir_all(&java_dir).await.unwrap_or_default();

            let mut links: Vec<(PathBuf, PathBuf)> = vec![];

            let manifest = match util::download_text_no_save_async(
                ctx.mp,
                &ver.manifest.url,
                "downloading java version manifest".to_string(),
            ).await {
                Ok(manifest) => manifest,
                Err(e) => {
                    ceprintln!(
                        "<r>failed to download vanilla java version manifest: {}</>",
                        e
                    );
                    return None;
                }
            };

            if ctx.conf.downloads.verify_hashes && !fs::verify_sha1_txt(&manifest, &ver.manifest.sha1) {
                ceprintln!(
                    "<y>java version manifest didn't match hash {}, using system java...</>",
                    ver.manifest.sha1
                );
                return None;
            }

            let mut manifest_de = serde_json::Deserializer::from_str(&manifest);
            let manifest_res = serde_path_to_error::deserialize::<_, ActualVanillaJavaVersionManifest>(&mut manifest_de);
            let manifest = match manifest_res {
                Ok(val) => val,
                Err(err) => panic!("err: {:#?}", err),
            };

            for (ref path, entry) in manifest.files {
                let dest = java_dir.join(path);

                if let VanillaJavaVersionEntry::File { downloads, executable } = entry {
                    let url = downloads.raw.url;

                    tokio::fs::create_dir_all(dest.parent().unwrap()).await.unwrap_or_default();

                    util::download_async(&ctx.mp, &url, &dest, format!("downloading $JAVA_HOME/{}", path)).await
                        .expect(&format!("failed to download $JAVA_HOME/{}", path));

                    let sha1 = downloads.raw.sha1;

                    if ctx.conf.downloads.verify_hashes && !fs::verify_sha1(&dest, &sha1).await {
                        ceprintln!(
                            "<y>file {} didn't match hash {}, using system java...</>",
                            dest.to_string_lossy(),
                            sha1
                        );
                        return None;
                    }

                    if executable && let Err(e) = fs::chmod_plus_x(&dest).await {
						ceprintln!("<y>failed to change permissions for file {}: {}</>", dest.to_string_lossy(), e);
                    }
                } else if let VanillaJavaVersionEntry::Link { target } = entry {
                    links.push((dest.clone(), dest.join(target)));
                }
            }

            for (dest, target) in links {
				tokio::fs::create_dir_all(dest.parent().unwrap()).await.unwrap_or_default();

                if let Err(e) = fs::symlink(target.clone(), dest.clone()) {
                    ceprintln!("<r>failed to link {} to {}: {}</>", dest.to_string_lossy(), target.to_string_lossy(), e);
                }
            }
		}

		None
	}

	pub async fn fetch_assets(
		&self,
		ctx: McCtx<'a>,
		version_json: VanillaVersionJson
	) {
		let indexes_dir = ctx.dirs.indexes_dir();
		let objects_dir = ctx.dirs.objects_dir();

		let indexes_path = &indexes_dir.join(format!("{}.json", version_json.asset_index.id));

		let asset_index = if !indexes_path.is_file() {
			let asset_index_url = version_json.asset_index.url.clone();
			util::download_text_async(
				ctx.mp,
				&asset_index_url,
				indexes_path,
				"Downloaded asset index".to_owned(),
			)
			.await
			.expect("Failed to download asset index json")
		} else {
			tokio::fs::read_to_string(indexes_path).await.unwrap()
		};

		let asset_index_json: AssetIndexJson =
			serde_json::from_str(&asset_index).expect("Failed to parse asset index json");
		let assets = asset_index_json.objects;

		let semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT_DOWNLOADS as usize));

		let download_futures = assets
			.iter()
			.map(|asset| {
				let hash = asset.1.hash.clone();
				let sem = Arc::clone(&semaphore);
				let mp_clone = ctx.mp.clone();
				let sha1 = asset.1.hash.clone();
				let name = asset.0;
				let objects_dir = objects_dir.clone();

				async move {
					let _permit = sem.acquire().await.unwrap();

					let dir = &hash[..2];
					let dir_full = objects_dir.join(dir);
					tokio::fs::create_dir_all(&dir_full).await.unwrap_or_default();

					let destination = dir_full.join(&hash);

					if destination.is_file() {
						if ctx.conf.downloads.verify_hashes && !fs::verify_sha1(&destination, &sha1).await {
                            ceprintln!(
                                "<y>file {} didn't match hash {}, redownloading...</>",
                                name,
                                sha1
                            );
						} else {
							return Ok(hash);
						}
					}

					let url = format!("https://resources.download.minecraft.net/{}/{}", dir, hash);
					let ret = match tokio::time::timeout(
						tokio::time::Duration::from_secs(60),
						util::download_async(&mp_clone, &url, &destination, name.to_string()),
					)
					.await
					{
						Ok(Ok(_)) => Ok(hash),
						Ok(Err(e)) => {
							eprintln!("Failed to download resource {}: {}", name, e);
							Err(format!("Download error: {}", e))
						}
						Err(_) => {
							eprintln!("Download timed out for resource {}", name);
							Err(format!("Download timeout: {}", hash))
						}
					};

					if ctx.conf.downloads.verify_hashes && !fs::verify_sha1(&destination, &sha1).await {
                        ceprintln!("<r>file {} didn't match hash {}</>", name, sha1);
                        std::process::exit(-1);
					}

					ret
				}
			})
			.collect::<Vec<_>>();

		futures_util::future::join_all(download_futures).await;
	}
}

impl<'a> McLoader<'a> for Vanilla {
	async fn install(&mut self, ctx: McCtx<'a>) {
		mem::check_if_valid(ctx.limit.clone());

		let manifest_txt = util::download_text_no_save_async(
			ctx.mp,
			&Self::game_versions(),
			"Downloaded vanilla manifest".to_owned(),
		)
		.await
		.expect("Failed to download vanilla manifest to RAM");

		let manifest: schema::VanillaManifest = serde_json::from_str(&manifest_txt).unwrap();

		let version = ctx
			.opt_version
			.clone()
			.unwrap_or(if ctx.conf.downloads.default_to_snapshot { manifest.latest.snapshot.clone() } else { manifest.latest.release.clone() });

		let vers = ctx.dirs.vers_dir();

		let binding = vers.join(version.as_str());
		let ver = ctx.version_dir.unwrap_or(&binding);

		self.ver_dir = Some(ver.to_path_buf());

		let libs = ver.join("libs");

		util::create_ver_dirs(ver.to_path_buf());

		let ver_url = schema::get_ver_json_url(manifest, version.clone());

		let ver_json_path = ver.join("version.json");
		let client_jar_path = ver.join("client.jar");

		let text = if ver_json_path.is_file() {
			std::fs::read_to_string(ver_json_path).expect("failed to read version.json")
		} else {
			println!("{}", ver_url);
			println!("{:?}", ver_json_path);

			util::download_text_async(
				ctx.mp,
				ver_url.as_str(),
				&ver_json_path,
				"downloaded version.json".to_owned(),
			)
			.await
			.expect("failed to download version.json")
		};

		let mut version_json_err = serde_json::Deserializer::from_str(&text);
		let version_json_res =
			serde_path_to_error::deserialize::<_, VanillaVersionJson>(&mut version_json_err);
		let version_json = match version_json_res {
			Ok(val) => val,
			Err(err) => panic!("err: {:#?}", err),
		};

		self.json = Some(version_json.clone());

		// download minecraft jar
		let client_url = version_json.downloads.client.url.clone();

		if !client_jar_path.is_file() {
			let _ = util::download_async(
				ctx.mp,
				client_url.as_str(),
				&client_jar_path,
				"Downloaded client jar".to_owned(),
			)
			.await
			.expect("Failed to download client jar");

			if ctx.conf.downloads.verify_hashes && !fs::verify_sha1(&client_jar_path, &version_json.downloads.client.sha1).await {
				ceprintln!(
					"<r>client jar didn't match hash {}</>",
					version_json.downloads.client.sha1
				);
				std::process::exit(-1);
			}
		}

		if !ctx.conf.java.use_system {
			let java_home = self.fetch_java(ctx.clone(), version_json.clone()).await;

			if let Some(home) = java_home
				&& !ctx.conf.java.use_system
			{
				self.java_exec = format!("{}/bin/java", home.to_string_lossy());
			}
		}

		self.fetch_libs(ctx.clone(), version_json.clone(), libs)
			.await;
		self.fetch_assets(ctx, version_json).await;
	}

	fn launch(&self, ctx: McLaunchCtx) {
		let Some(json) = &self.json else {
			eprintln!("launch called before install, terminating..");
			std::process::exit(-1);
		};

		let Some(ver_dir) = &self.ver_dir else {
			eprintln!(
				"launch called before install, version directory is not present; terminating.."
			);
			std::process::exit(-1);
		};

		let game_dir = util::resolve_game_dir(ctx.dirs.clone(), ver_dir.into(), ctx.conf);

		let assets_dir = ctx.dirs.assets_dir();
		let libs = ver_dir.join("libs");

		if !self.retain_asm_all {
			let _ = std::fs::remove_dir_all(libs.join("org").join("ow2").join("asm").join("asm-all"));
		}

		let mut classpath_paths = util::list_files_recursively(&libs);
		classpath_paths
			.retain(|p| matches!(p.extension().and_then(|e| e.to_str()), Some("jar" | "zip")));
		classpath_paths = util::launchwrapper_first(classpath_paths);
		classpath_paths.push(ver_dir.join("client.jar"));
		classpath_paths.extend(ctx.extra_classpath);
		let classpath = if std::env::consts::OS == "windows" {
			classpath_paths
				.iter()
				.map(|e| e.to_string_lossy())
				.collect::<Vec<_>>()
				.join(";")
		} else {
			classpath_paths
				.iter()
				.map(|e| e.to_string_lossy())
				.collect::<Vec<_>>()
				.join(":")
		};

		let mut jvm_args: Vec<String> = vec![format!("-Xmx{}", ctx.limit)];

		if ctx.javaagent {
			let agents_dir = game_dir.join("agents");
			std::fs::create_dir_all(&agents_dir).unwrap_or_default();

			let dir = std::fs::read_dir(agents_dir);

			if let Ok(dir) = dir {
				for f in dir {
					if let Ok(f) = f
						&& f.path().extension().is_some_and(|ext| ext == "jar")
					{
						let agent = format!("-javaagent:{}", f.path().display());

						jvm_args.push(agent);
					}
				}
			} else if let Err(e) = dir {
				eprintln!(
					"there was an error while reading javaagent mods from javaagents dir: {e}"
				);
			}
		}

		if let Some(arguments) = json.arguments.clone() {
			for arg in arguments.jvm {
				match arg {
					schema::VanillaJvmArgument::String(arg) => jvm_args.push(arg),
					schema::VanillaJvmArgument::ArgWithRule { rules, value } => {
						for rule in &rules {
							if schema::matches_os_rule(rule) {
								match value {
									schema::VanillaJvmArgumentValue::String(ref val) => {
										jvm_args.push(val.clone());
									}
									schema::VanillaJvmArgumentValue::Strings(ref vals) => {
										jvm_args.extend(vals.clone());
									}
								}
							}
						}
					}
				}
			}
		} else {
			jvm_args.extend(vec![
				"-Djava.library.path=${natives_directory}".to_owned(),
				"-Djna.tmpdir=${natives_directory}".to_owned(),
				"-Dorg.lwjgl.system.SharedLibraryExtractPath=${natives_directory}".to_owned(),
				"-Dio.netty.native.workdir=${natives_directory}".to_owned(),
				"-Dminecraft.launcher.brand=${launcher_name}".to_owned(),
				"-Dminecraft.launcher.version=${launcher_version}".to_owned(),
				"-cp".to_owned(),
				"${classpath}".to_owned(),
			]);
		}

		let jvm_args_resolved: Vec<String> = jvm_args
			.into_iter()
			.map(|arg| {
				arg.replace("${natives_directory}", &libs.to_string_lossy())
					.replace("${classpath}", &classpath)
					.replace("${launcher_name}", "mc_cli")
					.replace("${launcher_version}", env!("CARGO_PKG_VERSION"))
			})
			.collect::<Vec<_>>();

		let mut game_args: Vec<String> = vec![];
		let mut features: HashMap<String, bool> = HashMap::new();

		features.insert("is_demo_user".to_owned(), false);
		features.insert("has_custom_resolution".to_owned(), false);
		features.insert("has_quick_plays_support".to_owned(), false);
		features.insert("is_quick_play_singleplayer".to_owned(), false);
		features.insert("is_quick_play_multiplayer".to_owned(), false);
		features.insert("is_quick_play_realms".to_owned(), false);

		if let Some(arguments) = json.arguments.clone() {
			for arg in arguments.game {
				match arg {
					schema::VanillaGameArgument::String(arg) => game_args.push(arg),
					schema::VanillaGameArgument::ArgWithRule { rules, value } => {
						for rule in &rules {
							if schema::matches_arg_rule(features.clone(), rule) {
								match value {
									schema::VanillaGameArgumentValue::String(ref val) => {
										game_args.push(val.clone());
									}
									schema::VanillaGameArgumentValue::Strings(ref vals) => {
										game_args.extend(vals.clone());
									}
								}
							}
						}
					}
				}
			}
		} else if let Some(minecraft_arguments) = json.minecraft_arguments.clone() {
			let args = minecraft_arguments
				.split(' ')
				.map(|s| s.to_owned())
				.collect::<Vec<_>>();
			game_args.extend(args);
		}

		game_args.extend(ctx.extra_game_args);

		let game_args_resolved: Vec<String> = game_args
			.into_iter()
			.map(|arg| {
				arg.replace("${auth_player_name}", &ctx.username)
					.replace("${player_name}", &ctx.username)
					.replace(
						"${version_name}",
						ver_dir.file_name().unwrap().to_str().unwrap(),
					)
					.replace("${game_directory}", game_dir.to_str().unwrap())
					.replace("${auth_uuid}", &Uuid::new_v4().to_string())
					.replace("${auth_access_token}", "")
					.replace("${auth_session}", "")
					.replace("${clientid}", &Uuid::new_v4().to_string())
					.replace("${auth_xuid}", "0")
					.replace("${user_type}", "legacy")
					.replace("${version_type}", &json.kind)
					.replace("${user_properties}", "{}")
					.replace("${assets_index_name}", &json.asset_index.id)
					.replace("${assets_root}", assets_dir.to_str().unwrap())
					.replace("${game_assets}", assets_dir.to_str().unwrap())
			})
			.collect::<Vec<_>>();

		let mut cmd: Vec<String> = vec![];
		cmd.extend(jvm_args_resolved);

		if ctx.launchwrapper {
			let main = if self.main_class.is_empty() {
				"org.mcphackers.launchwrapper.Launch".to_owned()
			} else {
				self.main_class.clone()
			};
			cmd.push(main);
		} else {
			cmd.push(json.main_class.clone());
		}

		cmd.extend(game_args_resolved);

		println!("cmd: {:?}", cmd);

		let mut process = Command::new(&self.java_exec)
			.current_dir(game_dir)
			.args(&cmd)
			.stdout(Stdio::piped())
			.spawn()
			.expect("Failed to run Minecraft");

		let stdout = process.stdout.take().expect("Failed to take stdout");
		let reader = BufReader::new(stdout);
		for line in reader.lines() {
			let line = line.expect("Failed to read stdout line");
			println!("{}", line);
		}

		let status = process.wait().expect("Failed to wait for child");
		println!("Exited with {}", status);
	}

	fn game_versions() -> String {
		"https://launchermeta.mojang.com/mc/game/version_manifest.json".to_owned()
	}

	fn id() -> String {
		"vanilla".to_owned()
	}
}
