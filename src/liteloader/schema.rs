use std::path::PathBuf;

pub struct Liteloader {
	pub ver_dir: Option<PathBuf>,
	pub main_class: String,
	pub java_exec: String,
}

impl Default for Liteloader {
	fn default() -> Self {
		Self {
			main_class: "".to_string(),
			ver_dir: None,
			java_exec: "java".to_string(),
		}
	}
}
