use std::{error::Error, fs::{self, File}, io::{Read, Write}, path::{Path, PathBuf}};

use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use reqwest::blocking::Client;
use futures_util::StreamExt as _;

use crate::modrinth::schema::ModrinthProjectType;

#[derive(Debug, Clone)]
pub struct LauncherDirs {
	pub root_dir: PathBuf,
	pub game_dir: PathBuf,
	pub assets_dir: PathBuf,
	pub vers_dir: PathBuf,
	pub temp_dir: PathBuf
}

impl LauncherDirs {
	pub fn from_pdirs(dirs: directories::ProjectDirs) -> Self {
		let launcher_dir = dirs.data_dir();

		let _ = std::fs::create_dir_all(dirs.cache_dir());

		let temp_dir = dirs.cache_dir().to_path_buf();

		Self {
			root_dir: launcher_dir.to_path_buf(),
			game_dir: launcher_dir.join("game"),
			assets_dir: launcher_dir.join("assets"),
			vers_dir: launcher_dir.join("vers"),
			temp_dir
		}
	}

	pub fn mods_dir(&self) -> PathBuf {
		self.game_dir.join("mods")
	}

	pub fn resourcepacks_dir(&self) -> PathBuf {
		self.game_dir.join("resourcepacks")
	}

	pub fn saves_dir(&self) -> PathBuf {
		self.game_dir.join("saves")
	}

	pub fn logs_dir(&self) -> PathBuf {
		self.game_dir.join("logs")
	}

	pub fn downloads_dir(&self) -> PathBuf {
		self.game_dir.join("downloads")
	}

	pub fn data_dir(&self) -> PathBuf {
		self.game_dir.join("data")
	}

	pub fn config_dir(&self) -> PathBuf {
		self.game_dir.join("config")
	}

	pub fn options_txt(&self) -> PathBuf {
		self.game_dir.join("options.txt")
	}

	pub fn shaders_dir(&self) -> PathBuf {
		self.game_dir.join("shaderpacks")
	}

	pub fn game_dir(&self) -> PathBuf {
		self.game_dir.clone()
	}

	pub fn assets_dir(&self) -> PathBuf {
		self.assets_dir.clone()
	}

	pub fn objects_dir(&self) -> PathBuf {
		self.assets_dir.join("objects")
	}

	pub fn indexes_dir(&self) -> PathBuf {
		self.assets_dir.join("indexes")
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
}

pub fn download_text(mp: &MultiProgress, url: &str, out: &Path, msg: String) -> Result<String, Box<dyn Error>> {
    let client = Client::new();
    let mut resp = client.get(url).send()?;

    let total = resp.content_length().unwrap_or(0);
    let pb = mp.add(ProgressBar::new(total));
    pb.set_style(ProgressStyle::default_bar()
        .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta}) {msg}")
        .unwrap()
        .progress_chars("#>-"));

    let mut f = File::create(out)?;
    let mut buf = [0u8; 8192]; // use a stack array buffer
    let mut downloaded = Vec::new(); // store downloaded data here

    loop {
        let bytes = resp.read(&mut buf)?;
        if bytes == 0 { break; }

        f.write_all(&buf[..bytes])?;
        downloaded.extend_from_slice(&buf[..bytes]);

        pb.inc(bytes as u64);
    }
    pb.finish_with_message(msg);

    Ok(String::from_utf8(downloaded)?) // now return the full text
}

pub async fn download_text_async(mp: &MultiProgress, url: &str, out: &Path, msg: String) -> Result<String, Box<dyn Error>> {
    let client = reqwest::Client::new();
    let resp = client.get(url).send().await?;

    let total = resp.content_length().unwrap_or(0);
    let pb = mp.add(ProgressBar::new(total));
    pb.set_style(ProgressStyle::default_bar()
        .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta}) {msg}")
        .unwrap()
        .progress_chars("#>-"));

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

pub fn download_text_no_save(mp: &MultiProgress, url: &str, msg: String) -> Result<String, Box<dyn Error>> {
    let client = Client::new();
    let mut resp = client.get(url).send()?;

    let total = resp.content_length().unwrap_or(0);
    let pb = mp.add(ProgressBar::new(total));
    pb.set_style(ProgressStyle::default_bar()
        .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta}) {msg}")
        .unwrap()
        .progress_chars("#>-"));

    let mut buf = [0u8; 8192]; // use a stack array buffer
    let mut downloaded = Vec::new(); // store downloaded data here

    loop {
        let bytes = resp.read(&mut buf)?;
        if bytes == 0 { break; }

        downloaded.extend_from_slice(&buf[..bytes]);

        pb.inc(bytes as u64);
    }
    pb.finish_with_message(msg);

    Ok(String::from_utf8(downloaded)?) // now return the full text
}

pub async fn download_text_no_save_async(mp: &MultiProgress, url: &str, msg: String) -> Result<String, Box<dyn Error>> {
    let client = reqwest::Client::new();
    let resp = client.get(url).send().await?;

    let total = resp.content_length().unwrap_or(0);
    let pb = mp.add(ProgressBar::new(total));
    pb.set_style(ProgressStyle::default_bar()
        .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta}) {msg}")
        .unwrap()
        .progress_chars("#>-"));

    let mut stream = resp.bytes_stream();
    let mut data: Vec<u8> = vec![];

    while let Some(Ok(item)) = stream.next().await {
        data.extend(&item);

        pb.inc(item.len() as u64);
    }
    pb.finish_with_message(msg);

    Ok(String::from_utf8(data)?) // now return the full text
}

pub fn download(mp: &MultiProgress, url: &str, out: &Path, msg: String) -> Result<Vec<u8>, Box<dyn Error>> {
    let client = Client::new();
    let mut resp = client.get(url).send()?;

    let total = resp.content_length().unwrap_or(0);
    let pb = mp.add(ProgressBar::new(total));
    pb.set_style(ProgressStyle::default_bar()
        .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta}) {msg}")
        .unwrap()
        .progress_chars("#>-"));

    let mut f = File::create(out)?;
    let mut buf = [0u8; 8192];
    let mut downloaded = Vec::new();

    loop {
        let bytes = resp.read(&mut buf)?;
        if bytes == 0 { break; }

        f.write_all(&buf[..bytes])?;
        downloaded.extend_from_slice(&buf[..bytes]);

        pb.inc(bytes as u64);
    }
    pb.finish_with_message(msg);

    Ok(downloaded)
}

pub async fn download_async(mp: &MultiProgress, url: &str, out: &Path, msg: String) -> Result<Vec<u8>, Box<dyn Error>> {
    let client = reqwest::Client::new();
    let resp = client.get(url).send().await?;

    let total = resp.content_length().unwrap_or(0);
    let pb = mp.add(ProgressBar::new(total));
    pb.set_style(ProgressStyle::default_bar()
        .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta}) {msg}")
        .unwrap()
        .progress_chars("#>-"));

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


pub fn download_no_save(mp: &MultiProgress, url: &str, msg: String) -> Result<Vec<u8>, Box<dyn Error>> {
    let client = Client::new();
    let mut resp = client.get(url).send()?;

    let total = resp.content_length().unwrap_or(0);
    let pb = mp.add(ProgressBar::new(total));
    pb.set_style(ProgressStyle::default_bar()
        .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta}) {msg}")
        .unwrap()
        .progress_chars("#>-"));

    let mut buf = [0u8; 8192];
    let mut downloaded = Vec::new();

    loop {
        let bytes = resp.read(&mut buf)?;
        if bytes == 0 { break; }

        downloaded.extend_from_slice(&buf[..bytes]);

        pb.inc(bytes as u64);
    }
    pb.finish_with_message(msg);

    Ok(downloaded)
}

pub async fn download_no_save_async(mp: &MultiProgress, url: &str, msg: String) -> Result<Vec<u8>, Box<dyn Error>> {
    let client = reqwest::Client::new();
    let resp = client.get(url).send().await?;

    let total = resp.content_length().unwrap_or(0);
    let pb = mp.add(ProgressBar::new(total));
    pb.set_style(ProgressStyle::default_bar()
        .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta}) {msg}")
        .unwrap()
        .progress_chars("#>-"));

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
        for entry in fs::read_dir(dir).unwrap() {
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

        let _ = fs::create_dir_all(dest.parent().unwrap());
        match download_async(mp, url, &dest, "Downloaded launchwrapper jar".to_owned()).await {
            Ok(bytes) if !bytes.is_empty() => {
                println!("Downloaded {}", path);
            }
            _ => {
                let _ = fs::remove_file(&dest);
                eprintln!("Failed to download {}", path);
            }
        }
    }

    let _ = fs::remove_dir_all(libs_dir.join("net/minecraft/launchwrapper"));

    let vanilla_lw = libs_dir.join("net/minecraft/launchwrapper/1.12/launchwrapper-1.12.jar");
    let _ = fs::create_dir_all(vanilla_lw.parent().unwrap());
    if !vanilla_lw.exists() {
        match download_async(
            mp,
            "https://libraries.minecraft.net/net/minecraft/launchwrapper/1.12/launchwrapper-1.12.jar",
            &vanilla_lw,
            "Downloaded vanilla launchwrapper 1.12".to_owned(),
        ).await {
            Ok(bytes) if !bytes.is_empty() => {
                println!("Downloaded net/minecraft/launchwrapper/1.12/launchwrapper-1.12.jar");
            }
            _ => {
                let _ = fs::remove_file(&vanilla_lw);
                eprintln!("Failed to download vanilla launchwrapper 1.12");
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


pub fn create_dirs(dirs: LauncherDirs, ver: PathBuf) {
    let _ = fs::create_dir_all(dirs.game_dir());
    let _ = fs::create_dir_all(dirs.mods_dir());
    let _ = fs::create_dir_all(ver.join("libs"));
	let _ = fs::create_dir_all(dirs.objects_dir());
	let _ = fs::create_dir_all(dirs.indexes_dir());
}

