//! # Build::Contract::Target::Node::Installed: the SideCar Node majors provisioned for the host

/// The numeric Node majors installed under `Element/SideCar/<triple>/NODE`,
/// sorted ascending. A major counts only when its directory holds the host
/// Node executable; a non-numeric directory is ignored.
pub fn Fn(Root:&Path, Triple:&str) -> Vec<u32> {
	let Directory = Root.join("Element/SideCar").join(Triple).join("NODE");

	let mut Majors:Vec<u32> = match std::fs::read_dir(&Directory) {
		Ok(Entries) => Entries
			.flatten()
			.filter_map(|Entry| {
				let Name = Entry.file_name().to_string_lossy().to_string();

				let Major = Name.parse::<u32>().ok()?;

				match super::Executable::Fn(Root, Triple, &Name).is_file() {
					true => Some(Major),

					false => None,
				}
			})
			.collect(),

		Err(_Cause) => Vec::new(),
	};

	Majors.sort_unstable();

	Majors.dedup();

	Majors
}

use std::path::Path;
