use std::path::PathBuf;

pub struct Rift {
	pub ver_dir: Option<PathBuf>,
	pub main_class: String,
}

impl Default for Rift {
    fn default() -> Self {
        Self { ver_dir: None, main_class: "".to_string() }
    }
}
