//! # Release::Plan::Show: render one release plan as the lines the verb prints

/// Render one release plan as the lines the verb prints.
pub(crate) fn Fn(Plan:&Struct) {

	println!("release\t{}", Plan.Version);

	for Each in &Plan.Crates {
		println!(
			"  crate\t{}\t{}\t{} -> {}",

			Each.Name,

			Each.Path.display(),

			Each.Version,

			Plan.Version
		);
	}

	for Each in &Plan.Notes {
		println!("  entry\t{}", Each);
	}

	println!(
		"total\t{}\tmanifests\t{}\tentries",

		Plan.Crates.len(),

		Plan.Notes.len()
	);
}

use crate::Release::Struct;
