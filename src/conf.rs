use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, JsonSchema, Default, Debug, Clone)]
#[serde(default)]
pub struct Conf {
	#[serde(default)]
	pub downloads: DownloadsConf,

	#[serde(default)]
	pub game: GameConf,

	#[serde(default)]
	pub java: JavaConf,
}

#[derive(Deserialize, Serialize, Debug, JsonSchema, Clone)]
#[serde(default)]
pub struct GameConf {
	/// whether or not to separate game directories for each version (default: false)
	pub game_dir_mode: GameDirMode,
}

#[derive(Deserialize, Serialize, Debug, JsonSchema, Clone, Default)]
#[serde(default)]
pub struct JavaConf {
	/// whether or not to use the jre in your $PATH (default: false)
	pub use_system: bool,
}

#[derive(Deserialize, Serialize, Debug, JsonSchema, Clone, Copy, PartialEq, Eq)]
pub enum GameDirMode {
	/// use the same game directory for all versions (default)
	Shared,

	/// use a different game directory for each version
	Separate,

	/// same as separate, but symlink saves to the same directory
	SharedSaves,
}

#[derive(Deserialize, Serialize, Debug, JsonSchema, Clone)]
#[serde(default)]
pub struct DownloadsConf {
	/// whether or not to verify file hashes (if available) (default: false)
	pub verify_hashes: bool,

	/// whether to default to downloading the latest snapshot or the latest release (when the user doesn't specify a param) (default: true)
	pub default_to_snapshot: bool,

	/// maximum amount of concurrent downloads
	#[serde(deserialize_with = "deserialize_min_one")]
	pub max_concurrent_downloads: usize,
}

fn deserialize_min_one<'de, D>(deserializer: D) -> Result<usize, D::Error>
where
	D: serde::Deserializer<'de>,
{
	let value = usize::deserialize(deserializer)?;

	if value < 1 {
		return Err(serde::de::Error::custom("must be at least 1"));
	}

	Ok(value)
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
			default_to_snapshot: true,
			max_concurrent_downloads: 8,
		}
	}
}
