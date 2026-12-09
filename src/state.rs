use std::sync::OnceLock;

use color_print::ceprintln;
use directories::ProjectDirs;

use crate::{
	conf,
	util::{self, LauncherDirs},
	web,
};

static STATE: OnceLock<LauncherState> = OnceLock::new();

#[derive(Debug, Clone)]
pub struct LauncherState {
	pub http: web::Http,
	pub dirs: LauncherDirs,
	pub conf: conf::Conf,
}

impl LauncherState {
	fn new() -> Self {
		let pdirs = ProjectDirs::from("me", "illia", "mc_cli").unwrap();
		let dirs = util::LauncherDirs::from_pdirs(pdirs);

		let conf: conf::Conf = if let Ok(conf) = std::fs::read_to_string(dirs.launcher_config()) {
			match toml::from_str::<conf::Conf>(&conf) {
				Ok(conf) => conf,
				Err(e) => {
					ceprintln!("<r>{}</>", e);

					std::process::exit(-1)
				}
			}
		} else {
			let conf = conf::Conf::default();
			let txt = toml::to_string_pretty(&conf).unwrap();

			let _ = std::fs::write(dirs.launcher_config(), txt);

			conf
		};

		let dirs: util::LauncherDirs = dirs.with_game_dir_mode(conf.game.game_dir_mode);

		Self {
			http: web::Http::new(),
			dirs,
			conf,
		}
	}

	pub fn get() -> &'static Self {
		STATE.get_or_init(Self::new)
	}
}
