//! # Template::Tests::Registry::Names_Match_Element_Template_Directories: Assert the registry names are exactly the Element directories exporting a template.

/// Assert `Registry::Names` is exactly the sorted Element directories that
/// export `Source/Template.rs` or the legacy `Template.rs`.
#[test]
fn Names_Match_Element_Template_Directories() {
	let Element_Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");

	let mut Expected: Vec<String> = std::fs::read_dir(&Element_Root)
		.expect("Element directory")
		.flatten()
		.filter_map(|Entry| {
			let Directory = Entry.path();

			if !Directory.is_dir() {
				return None;
			}

			if !Directory.join("Template.rs").is_file()
				&& !Directory.join("Source/Template.rs").is_file()
			{
				return None;
			}

			Directory
				.file_name()
				.map(|Each| Each.to_string_lossy().to_string())
		})
		.collect();

	Expected.sort();

	let Actual: Vec<String> = crate::Template::Registry::Names
		.iter()
		.map(|Each| (*Each).to_string())
		.collect();

	assert!(!Actual.is_empty(), "every Element exports a template");

	assert_eq!(
		Actual, Expected,
		"the registry names are exactly the Element template directories"
	);
}

use std::path::Path;
