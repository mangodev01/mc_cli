use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Default, Debug, Clone)]
#[serde(default)]
pub struct Conf {
	#[serde(default)]
	pub downloads: DownloadsConf,

	#[serde(default)]
	pub game: GameConf
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct GameConf {
	pub separate_game_dirs: bool
}

impl Default for GameConf {
    fn default() -> Self {
        Self { separate_game_dirs: false }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct DownloadsConf {
	pub verify_hashes: bool
}

impl Default for DownloadsConf {
    fn default() -> Self {
        Self { verify_hashes: false }
    }
}

