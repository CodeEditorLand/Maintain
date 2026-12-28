//! # Build::Transaction::Frontend::Sky_Digest: content digest of the built Sky pages

/// Format tag of the Sky pages digest.
const TAG:&str = "land-frontend-sky/1";

/// Content digest of the built Sky pages tree (`Element/Sky/Target`): sorted
/// relative paths and per-file content digests. `None` when the tree is absent
/// or empty. The tree is the ~6 MB Astro page shell, so hashing it is cheap
/// and lets a repair skip the Sky build when only the materialized frontend
/// was lost.
pub(crate) fn Fn(Sky:&std::path::Path) -> Option<String> {

	if !Sky.is_dir() {
		return None;
	}

	let mut Files:Vec<String> = Vec::new();

	Collect(Sky, Sky, &mut Files);

	if Files.is_empty() {
		return None;
	}

	Files.sort();

	let mut Material:Vec<u8> = Vec::new();

	Material.extend_from_slice(TAG.as_bytes());

	Material.push(0);

	for Rel in &Files {
		let Ok(Bytes) = std::fs::read(Sky.join(Rel)) else {
			continue;
		};

		Material.extend_from_slice(Rel.as_bytes());

		Material.push(0);

		Material
			.extend_from_slice(Hosted::Digest::Bytes::Fn(&Bytes).as_bytes());

		Material.push(b'\n');
	}

	Some(Hosted::Digest::Bytes::Fn(&Material))
}

/// Collect file paths relative to `Root` with forward-slash separators.
fn Collect(Root:&std::path::Path, Dir:&std::path::Path, Out:&mut Vec<String>) {

	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		let Is_Dir = std::fs::symlink_metadata(&Path)
			.map(|Meta| Meta.is_dir())
			.unwrap_or(false);

		if Is_Dir {
			Collect(Root, &Path, Out);
		} else if let Ok(Rel) = Path.strip_prefix(Root) {
			Out.push(Hosted::Path::Slash::Fn(&Rel.to_string_lossy()));
		}
	}
}
