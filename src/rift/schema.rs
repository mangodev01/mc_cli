use std::path::PathBuf;

pub struct Rift {
	pub ver_dir: Option<PathBuf>,
	pub main_class: String,
	pub java_exec: String,
}

impl Default for Rift {
	fn default() -> Self {
		Self {
			ver_dir: None,
			main_class: "".to_string(),
			java_exec: "".to_string(),
		}
	}
}
