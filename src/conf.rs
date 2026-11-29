use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Default, Debug, Clone)]
#[serde(default)]
pub struct Conf {
	#[serde(default)]
	pub downloads: DownloadsConf,

	#[serde(default)]
	pub game: GameConf,

	#[serde(default)]
	pub java: JavaConf,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct GameConf {
	/// whether or not to separate game directories for each version (default: false)
	pub game_dir_mode: GameDirMode,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct JavaConf {
	/// whether or not to use the jre in your $PATH (default: false)
	pub use_system: bool,
}

impl Default for JavaConf {
	fn default() -> Self {
		Self { use_system: false }
	}
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub enum GameDirMode {
	/// use the same game directory for all versions (default)
	Shared,

	/// use a different game directory for each version
	Separate,

	/// same as separate, but symlink saves to the same directory
	SharedSaves,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct DownloadsConf {
	/// whether or not to verify file hashes (if available) (default: false)
	pub verify_hashes: bool,
}

impl Default for GameConf {
	fn default() -> Self {
		Self {
			game_dir_mode: GameDirMode::Shared,
		}
	}
}

impl Default for DownloadsConf {
	fn default() -> Self {
		Self {
			verify_hashes: false,
		}
	}
}
