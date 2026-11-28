use std::path::PathBuf;

pub struct Quilt {
	pub ver_dir: Option<PathBuf>,
	pub main_class: String,
}

impl Default for Quilt {
	fn default() -> Self {
		Self {
			main_class: "".to_string(),
			ver_dir: None,
		}
	}
}
