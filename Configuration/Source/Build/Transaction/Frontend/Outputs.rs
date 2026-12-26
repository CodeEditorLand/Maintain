//! # Build::Transaction::Frontend::Outputs: metadata manifest digest of the materialized frontend

/// Format tag of the output manifest digest.
const TAG:&str = "land-frontend-outputs/1";

/// Digest of the output tree's metadata manifest: every entry's normalized
/// relative path, kind (`d` directory, `f` file) and, for files, byte length,
/// folded in sorted path order. `None` when the root is missing or is not a
/// directory.
///
/// This is a validity check, not a content digest: walking the ~39k-entry
/// `Target/frontend` tree is cheap, while re-hashing its 1.6 GB is not.
pub(crate) fn Fn(Output:&std::path::Path) -> Option<String> {
	let Meta = std::fs::symlink_metadata(Output).ok()?;

	if !Meta.is_dir() {
		return None;
	}

	let mut Entries:Vec<(String, String)> = Vec::new();

	Walk(Output, Output, &mut Entries);

	Entries.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	let mut Material:Vec<u8> = Vec::new();

	Material.extend_from_slice(TAG.as_bytes());

	Material.push(0);

	for (_, Line) in &Entries {
		Material.extend_from_slice(Line.as_bytes());

		Material.push(0);
	}

	Some(Hosted::Digest::Bytes::Fn(&Material))
}

/// Collect `(relative path, manifest line)` for one directory tree.
fn Walk(
	Root:&std::path::Path,

	Dir:&std::path::Path,

	Out:&mut Vec<(String, String)>,
) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		let Ok(Meta) = std::fs::symlink_metadata(&Path) else {
			continue;
		};

		let Ok(Rel) = Path.strip_prefix(Root) else {
			continue;
		};

		let Rel = Rel.to_string_lossy().replace('\\', "/");

		if Meta.is_dir() {
			Out.push((Rel.clone(), format!("d\0{Rel}")));

			Walk(Root, &Path, Out);
		} else {
			Out.push((Rel.clone(), format!("f\0{Rel}\0{}", Meta.len())));
		}
	}
}
