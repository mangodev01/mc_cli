use std::{
	error::Error,
	fs::File,
	io::Write as _,
	path::{Path, PathBuf},
	sync::OnceLock,
};

use crate::fs;

use futures_util::StreamExt as _;
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};

use crate::{app::OpenTargetKind, conf, modrinth::schema::ModrinthProjectType};

static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();

pub fn client() -> &'static reqwest::Client {
	CLIENT.get_or_init(|| reqwest::Client::new())
}

#[macro_export]
macro_rules! dbg_dev {
	($val:expr $(,)?) => {{
		let val = $val;
		#[cfg(debug_assertions)]
		eprintln!(
			"[{}:{}] {} = {:#?}",
			file!(),
			line!(),
			stringify!($val),
			&val
		);
		val
	}};
}

#[derive(Debug, Clone)]
pub struct LauncherDirs {
	pub config_dir: PathBuf,
	pub root_dir: PathBuf,
	pub temp_dir: PathBuf,
	game_dir_mode: conf::GameDirMode,
	version_dir: Option<PathBuf>,
}

impl LauncherDirs {
	pub fn from_pdirs(dirs: directories::ProjectDirs) -> Self {
		let launcher_dir = dirs.data_dir();

		let _ = std::fs::create_dir_all(dirs.cache_dir());

		let temp_dir = dirs.cache_dir().to_path_buf();
		let config_dir = dirs.config_local_dir().to_path_buf();

		Self {
			config_dir,
			root_dir: launcher_dir.to_path_buf(),
			temp_dir,
			game_dir_mode: conf::GameDirMode::Shared,
			version_dir: None,
		}
	}

	pub fn with_game_dir_mode(mut self, mode: conf::GameDirMode) -> Self {
		self.game_dir_mode = mode;
		self
	}

	pub fn with_version_dir(mut self, version_dir: PathBuf) -> Self {
		self.version_dir = Some(version_dir);
		self
	}

	fn get_or_create(&self, path: PathBuf) -> PathBuf {
		let _ = std::fs::create_dir_all(&path);
		path
	}

	pub fn assets_dir(&self) -> PathBuf {
		self.get_or_create(self.root_dir.join("assets"))
	}

	pub fn game_dir(&self) -> PathBuf {
		let game_dir = match self.game_dir_mode {
			conf::GameDirMode::Shared => self.root_dir.join("game"),
			conf::GameDirMode::Separate => self
				.version_dir
				.as_ref()
				.map(|ver_dir| ver_dir.join("game"))
				.unwrap_or_else(|| self.root_dir.join("game")),
			conf::GameDirMode::SharedSaves => match self.version_dir.as_ref() {
				Some(ver_dir) => {
					let game_dir = ver_dir.join("game");
					let shared_saves = self.root_dir.join("game").join("saves");
					let version_saves = game_dir.join("saves");

					let _ = std::fs::create_dir_all(&game_dir);
					let _ = std::fs::create_dir_all(&shared_saves);

					if !version_saves.exists() {
						let _ = fs::symlink(&shared_saves, &version_saves);
					}

					game_dir
				}
				None => self.root_dir.join("game"),
			},
		};

		self.get_or_create(game_dir)
	}

	pub fn root_dir(&self) -> PathBuf {
		self.get_or_create(self.root_dir.clone())
	}

	pub fn mods_dir(&self) -> PathBuf {
		self.get_or_create(self.game_dir().join("mods"))
	}

	pub fn vers_dir(&self) -> PathBuf {
		self.get_or_create(self.root_dir().join("vers"))
	}

	pub fn resourcepacks_dir(&self) -> PathBuf {
		self.get_or_create(self.game_dir().join("resourcepacks"))
	}

	pub fn saves_dir(&self) -> PathBuf {
		self.get_or_create(self.game_dir().join("saves"))
	}

	pub fn logs_dir(&self) -> PathBuf {
		self.get_or_create(self.game_dir().join("logs"))
	}

	pub fn downloads_dir(&self) -> PathBuf {
		self.get_or_create(self.game_dir().join("downloads"))
	}

	pub fn data_dir(&self) -> PathBuf {
		self.get_or_create(self.game_dir().join("data"))
	}

	pub fn config_dir(&self) -> PathBuf {
		self.get_or_create(self.game_dir().join("config"))
	}

	pub fn options_txt(&self) -> PathBuf {
		self.game_dir().join("options.txt")
	}

	pub fn shaders_dir(&self) -> PathBuf {
		self.get_or_create(self.game_dir().join("shaderpacks"))
	}

	pub fn objects_dir(&self) -> PathBuf {
		self.get_or_create(self.assets_dir().join("objects"))
	}

	pub fn indexes_dir(&self) -> PathBuf {
		self.get_or_create(self.assets_dir().join("indexes"))
	}

	pub fn java_dir(&self) -> PathBuf {
		self.get_or_create(self.root_dir.join("java"))
	}

	pub fn launcher_config(&self) -> PathBuf {
		self.get_or_create(self.config_dir.clone())
			.join("conf.toml")
	}

	pub fn dir_for_modrinth(&self, kind: &ModrinthProjectType) -> Option<PathBuf> {
		match kind {
			ModrinthProjectType::Mod => Some(self.mods_dir()),
			ModrinthProjectType::ResourcePack => Some(self.resourcepacks_dir()),

			// TODO: ask for world to install the datapack to
			ModrinthProjectType::DataPack => None,

			ModrinthProjectType::Shader => Some(self.shaders_dir()),
			ModrinthProjectType::Modpack => Some(self.temp_dir.clone()),
		}
	}

	pub fn dir_for_target(&self, target: OpenTargetKind) -> PathBuf {
		match target {
			OpenTargetKind::Game => self.game_dir(),
			OpenTargetKind::Shader => self.shaders_dir(),
			OpenTargetKind::Mods => self.mods_dir(),
			OpenTargetKind::ResourcePacks => self.resourcepacks_dir(),
			OpenTargetKind::Saves => self.saves_dir(),
			OpenTargetKind::Logs => self.logs_dir(),
			OpenTargetKind::Downloads => self.downloads_dir(),
			OpenTargetKind::Data => self.data_dir(),
			OpenTargetKind::Config => self.config_dir(),
			OpenTargetKind::McOptions => self.options_txt(),
			OpenTargetKind::Java => self.java_dir(),
			OpenTargetKind::Versions => self.vers_dir(),
		}
	}
}

pub async fn download_text_async(
	mp: &MultiProgress,
	url: &str,
	out: &Path,
	msg: String,
) -> Result<String, Box<dyn Error>> {
	let client = client();
	let resp = client.get(url).send().await?;

	let total = resp.content_length().unwrap_or(0);
	let pb = mp.add(ProgressBar::new(total));
	pb.set_style(
		ProgressStyle::default_bar()
			.template(
				"{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta}) {msg}",
			)
			.unwrap()
			.progress_chars("#>-"),
	);

	let mut f = File::create(out)?;
	let mut stream = resp.bytes_stream();
	let mut data: Vec<u8> = vec![];

	while let Some(Ok(item)) = stream.next().await {
		f.write_all(&item)?;
		data.extend(&item);

		pb.inc(item.len() as u64);
	}
	pb.finish_with_message(msg);

	Ok(String::from_utf8(data)?) // now return the full text
}

pub async fn download_text_no_save_async(
	mp: &MultiProgress,
	url: &str,
	msg: String,
) -> Result<String, Box<dyn Error>> {
	let client = client();
	let resp = client.get(url).send().await?;

	let total = resp.content_length().unwrap_or(0);
	let pb = mp.add(ProgressBar::new(total));
	pb.set_style(
		ProgressStyle::default_bar()
			.template(
				"{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta}) {msg}",
			)
			.unwrap()
			.progress_chars("#>-"),
	);

	let mut stream = resp.bytes_stream();
	let mut data: Vec<u8> = vec![];

	while let Some(Ok(item)) = stream.next().await {
		data.extend(&item);

		pb.inc(item.len() as u64);
	}
	pb.finish_with_message(msg);

	Ok(String::from_utf8(data)?) // now return the full text
}

pub async fn download_async(
	mp: &MultiProgress,
	url: &str,
	out: &Path,
	msg: String,
) -> Result<Vec<u8>, Box<dyn Error>> {
	let client = client();
	let resp = client.get(url).send().await?;

	let total = resp.content_length().unwrap_or(0);
	let pb = mp.add(ProgressBar::new(total));
	pb.set_style(
		ProgressStyle::default_bar()
			.template(
				"{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta}) {msg}",
			)
			.unwrap()
			.progress_chars("#>-"),
	);

	let mut f = File::create(out)?;
	let mut data: Vec<u8> = vec![];
	let mut stream = resp.bytes_stream();

	while let Some(Ok(item)) = stream.next().await {
		data.extend(&item);
		f.write_all(&item)?;

		pb.inc(item.len() as u64);
	}
	pb.finish_with_message(msg);

	Ok(data)
}

pub async fn download_no_save_async(
	mp: &MultiProgress,
	url: &str,
	msg: String,
) -> Result<Vec<u8>, Box<dyn Error>> {
	let client = client();
	let resp = client.get(url).send().await?;

	let total = resp.content_length().unwrap_or(0);
	let pb = mp.add(ProgressBar::new(total));
	pb.set_style(
		ProgressStyle::default_bar()
			.template(
				"{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta}) {msg}",
			)
			.unwrap()
			.progress_chars("#>-"),
	);

	let mut stream = resp.bytes_stream();
	let mut data: Vec<u8> = vec![];

	while let Some(Ok(item)) = stream.next().await {
		data.extend(&item);

		pb.inc(item.len() as u64);
	}
	pb.finish_with_message(msg);

	Ok(data)
}

pub fn list_files_recursively(dir: &Path) -> Vec<PathBuf> {
	let mut files = Vec::new();
	if dir.is_dir() {
		for entry in std::fs::read_dir(dir).unwrap() {
			let entry = entry.unwrap();
			let path = entry.path();
			if path.is_dir() {
				files.extend(list_files_recursively(&path));
			} else {
				files.push(path);
			}
		}
	}
	files
}

const MCPHACKERS_LAUNCHWRAPPER: &[(&str, &str)] = &[
	(
		"org/mcphackers/launchwrapper/1.3.0/launchwrapper-1.3.0.jar",
		"https://maven.glass-launcher.net/releases/org/mcphackers/launchwrapper/1.3.0/launchwrapper-1.3.0.jar",
	),
	(
		"org/ow2/asm/asm/9.10.1/asm-9.10.1.jar",
		"https://maven.fabricmc.net/org/ow2/asm/asm/9.10.1/asm-9.10.1.jar",
	),
	(
		"org/ow2/asm/asm-tree/9.10.1/asm-tree-9.10.1.jar",
		"https://maven.fabricmc.net/org/ow2/asm/asm-tree/9.10.1/asm-tree-9.10.1.jar",
	),
	(
		"org/ow2/asm/asm-commons/9.10.1/asm-commons-9.10.1.jar",
		"https://maven.fabricmc.net/org/ow2/asm/asm-commons/9.10.1/asm-commons-9.10.1.jar",
	),
	(
		"org/json/json/20230311/json-20230311.jar",
		"https://mcphackers.org/libraries/org/json/json/20230311/json-20230311.jar",
	),
];

pub async fn download_mcphackers_launchwrapper(mp: &MultiProgress, libs_dir: &Path) {
	for (path, url) in MCPHACKERS_LAUNCHWRAPPER {
		let dest = libs_dir.join(path);
		if dest.exists() {
			continue;
		}

		let _ = std::fs::create_dir_all(dest.parent().unwrap());
		match download_async(mp, url, &dest, "downloaded launchwrapper jar".to_owned()).await {
			Ok(bytes) if !bytes.is_empty() => {
				println!("downloaded {}", path);
			}
			_ => {
				let _ = std::fs::remove_file(&dest);
				eprintln!("failed to download {}", path);
			}
		}
	}

	let _ = std::fs::remove_dir_all(libs_dir.join("net/minecraft/launchwrapper"));

	let vanilla_lw = libs_dir.join("net/minecraft/launchwrapper/1.12/launchwrapper-1.12.jar");
	let _ = std::fs::create_dir_all(vanilla_lw.parent().unwrap());
	if !vanilla_lw.exists() {
		match download_async(
			mp,
			"https://libraries.minecraft.net/net/minecraft/launchwrapper/1.12/launchwrapper-1.12.jar",
			&vanilla_lw,
			"downloaded vanilla launchwrapper 1.12".to_owned(),
		)
		.await
		{
			Ok(bytes) if !bytes.is_empty() => {
				println!("downloaded net/minecraft/launchwrapper/1.12/launchwrapper-1.12.jar");
			}
			_ => {
				let _ = std::fs::remove_file(&vanilla_lw);
				eprintln!("failed to download vanilla launchwrapper 1.12");
			}
		}
	}
}

pub fn launchwrapper_first(paths: Vec<PathBuf>) -> Vec<PathBuf> {
	let mut front = Vec::new();
	let mut rest = Vec::new();
	for path in paths {
		let s = path.to_string_lossy();
		if s.contains("mcphackers") && s.contains("launchwrapper") {
			front.push(path);
		} else {
			rest.push(path);
		}
	}
	front.extend(rest);
	front
}

pub fn resolve_game_dir(dirs: LauncherDirs, ver_dir: PathBuf, conf: conf::Conf) -> PathBuf {
	dirs.with_game_dir_mode(conf.game.game_dir_mode)
		.with_version_dir(ver_dir)
		.game_dir()
}

pub fn create_ver_dirs(ver: PathBuf) {
	let _ = std::fs::create_dir_all(ver.join("libs"));
}
