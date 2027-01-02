//! # Format::Tests::Exclusion::Render::Orders_Settings_Entries: Assert the settings mirror sorts map keys and keeps descriptor array order.

/// Assert the three settings maps are sorted by key and the excluded folders
/// array keeps the descriptor order.
#[test]
fn Orders_Settings_Entries() {
	let Settings = crate::Exclusion::Render::Settings();

	for Section in ["files.exclude", "files.watcherExclude", "search.exclude"] {
		let Marker = format!("    \"{Section}\": {{\n");

		let Rest = Settings
			.split(Marker.as_str())
			.nth(1)
			.expect("the settings carry the section");

		let Body = Rest.split("    }").next().expect("the section closes");

		let Keys: Vec<&str> = Body
			.lines()
			.filter_map(|Line| {
				let Line = Line.trim();

				let Rest = Line.strip_prefix('"')?;

				Rest.split('"').next()
			})
			.collect();

		let mut Sorted = Keys.clone();

		Sorted.sort();

		assert_eq!(Keys, Sorted, "{Section} map keys are sorted");
	}

	let Folders: Vec<String> = crate::Exclusion::Source::Rules()
		.iter()
		.flat_map(|Each| {
			Each.Excluded_Folder
				.iter()
				.map(|Folder| (*Folder).to_string())
		})
		.collect();

	let Rest = Settings
		.split("    \"formatFiles.excludedFolders\": [\n")
		.nth(1)
		.expect("the settings carry the excluded folders array");

	let Body = Rest
		.split("    ],\n")
		.next()
		.expect("the folder array closes");

	let Rendered: Vec<String> = Body
		.lines()
		.filter_map(|Line| {
			let Line = Line.trim().trim_end_matches(',');

			let Inner = Line.strip_prefix('"')?.strip_suffix('"')?;

			Some(Inner.to_string())
		})
		.collect();

	assert_eq!(Rendered, Folders, "the excluded folders keep descriptor order");
}
