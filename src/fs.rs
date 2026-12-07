use std::path::{Component, PathBuf};
#[cfg(unix)]
use std::path::Path;

use sha1::Digest as _;
use tokio::io::AsyncReadExt as _;

#[cfg(unix)]
pub fn symlink<P: AsRef<Path>, Q: AsRef<Path>>(original: P, link: Q) -> std::io::Result<()> {
	std::os::unix::fs::symlink(original, link)
}

#[cfg(windows)]
pub fn symlink<P: AsRef<Path>, Q: AsRef<Path>>(original: P, link: Q) -> std::io::Result<()> {
	let original = original.as_ref();
	let link = link.as_ref();

	// a relative target is resolved against the link's parent, not the cwd
	let resolved = match link.parent() {
		Some(parent) if original.is_relative() => parent.join(original),
		_ => original.to_path_buf(),
	};

	if resolved.is_dir() {
		std::os::windows::fs::symlink_dir(original, link)
	} else {
		std::os::windows::fs::symlink_file(original, link)
	}
}

#[cfg(unix)]
pub async fn chmod_plus_x(path: &Path) -> std::io::Result<()> {
	use std::os::unix::fs::PermissionsExt;

	let mut perms = tokio::fs::metadata(path).await?.permissions();
	perms.set_mode(perms.mode() | 0o111);
	tokio::fs::set_permissions(path, perms).await?;

	Ok(())
}

#[cfg(not(unix))]
pub async fn chmod_plus_x(path: &Path) -> std::io::Result<()> {
	Ok(())
}

pub async fn verify_sha1(path: &std::path::Path, expected: &str) -> bool {
	let Ok(mut file) = tokio::fs::File::open(path).await else {
		return false;
	};
	let mut hasher = sha1::Sha1::new();
	let mut buf = vec![0u8; 64 * 1024];

	loop {
		let Ok(n) = file.read(&mut buf).await else {
			return false;
		};

		if n == 0 {
			break;
		}
		hasher.update(&buf[..n]);
	}

	hex::encode(hasher.finalize()).eq_ignore_ascii_case(expected)
}

pub fn verify_sha1_txt(text: &str, expected: &str) -> bool {
	hex::encode(sha1::Sha1::digest(text.as_bytes())).eq_ignore_ascii_case(expected)
}

pub fn safe_join(base: &Path, untrusted: &str) -> Option<PathBuf> {
    let mut out = base.to_path_buf();

    for component in Path::new(untrusted).components() {
        match component {
            Component::Normal(part) => out.push(part),
            Component::CurDir => {}
            _ => return None, // RootDir, Prefix, ParentDir
        }
    }

    (out != base).then_some(out)
}

pub fn safe_file_name(name: &str) -> Option<&std::ffi::OsStr> {
    let mut components = Path::new(name).components();
    match (components.next(), components.next()) {
        (Some(Component::Normal(part)), None) => Some(part),
        _ => None,
    }
}
