//! # ServiceGraph::WalkFiles: recursively list files with matching extensions
//!
//! ## Contract
//!
//! - `Fn(Directory, Extensions) -> Vec<PathBuf>`: every regular file below
//!   `Directory` whose name ends with one of `Extensions`, in sorted traversal
//!   order. A missing or unreadable directory yields an empty list.
//!
//! ## Limits
//!
//! - Sorted traversal makes reports deterministic across file systems.

/// Recursively list files under `Directory` whose name ends with an extension.
pub fn Fn(
	Directory:&std::path::Path,

	Extensions:&[&str],
) -> Vec<std::path::PathBuf> {

	let mut Output = Vec::new();

	Walk(Directory, Extensions, &mut Output);

	Output
}

fn Walk(
	Directory:&std::path::Path,

	Extensions:&[&str],

	Output:&mut Vec<std::path::PathBuf>,
) {

	let Ok(Entries) = std::fs::read_dir(Directory) else {
		return;
	};

	let mut Paths:Vec<std::path::PathBuf> = Entries
		.filter_map(|Each| Each.ok().map(|Entry| Entry.path()))
		.collect();

	Paths.sort();

	for Full in Paths {
		let Ok(Meta) = std::fs::metadata(&Full) else {
			continue;
		};

		if Meta.is_dir() {
			Walk(&Full, Extensions, Output);
		} else if let Some(Name) =
			Full.file_name().and_then(|Each| Each.to_str())

		{
			if Extensions.iter().any(|Extension| Name.ends_with(Extension)) {
				Output.push(Full);
			}
		}
	}
}
