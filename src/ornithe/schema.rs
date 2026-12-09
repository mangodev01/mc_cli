use std::path::PathBuf;

pub struct Ornithe {
	pub ver_dir: Option<PathBuf>,
	pub main_class: String,
	pub java_exec: String,
	pub jvm_args: Vec<String>,
}

impl Default for Ornithe {
	fn default() -> Self {
		Self {
			main_class: "".to_string(),
			ver_dir: None,
			java_exec: "java".to_string(),
			jvm_args: vec![],
		}
	}
}
