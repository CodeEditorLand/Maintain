//! # Format::Tests::Exclusion::Render::Projects_Every_Descriptor_Entry: Assert every mirror renders every entry of the one descriptor.

/// Assert the prettier, rustfmt and settings mirrors carry each descriptor
/// entry and are deterministic.
#[test]
fn Projects_Every_Descriptor_Entry() {
	let Prettier = crate::Exclusion::Render::Prettier();

	assert!(
		Prettier.starts_with(crate::Exclusion::Render::Header),
		"the prettier mirror opens with the generated header"
	);

	let Rustfmt = crate::Exclusion::Render::Rustfmt();

	let Settings = crate::Exclusion::Render::Settings();

	for Rule in crate::Exclusion::Source::Rules() {
		for Pattern in Rule.Prettier {
			assert!(
				Prettier.contains(&format!("{Pattern}\n")),
				"the prettier mirror carries {Pattern}"
			);
		}

		for Entry in Rule.Rustfmt {
			assert!(
				Rustfmt.contains(&format!("\t\"{Entry}\",\n")),
				"the rustfmt mirror carries {Entry}"
			);
		}

		for (Key, Value) in Rule.Files_Exclude {
			assert!(
				Settings.contains(&format!("        \"{Key}\": {Value}")),
				"the settings mirror carries files.exclude {Key}"
			);
		}

		for Key in Rule.Watcher_Exclude {
			assert!(
				Settings.contains(&format!("        \"{Key}\": true")),
				"the settings mirror carries the watcher key {Key}"
			);
		}

		for (Key, Value) in Rule.Search_Exclude {
			assert!(
				Settings.contains(&format!("        \"{Key}\": {Value}")),
				"the settings mirror carries search.exclude {Key}"
			);
		}

		for Pattern in Rule.Format_Files {
			assert!(
				Settings.contains(*Pattern),
				"the settings mirror carries the formatFiles fragment {Pattern}"
			);
		}

		for Folder in Rule.Excluded_Folder {
			assert!(
				Settings.contains(&format!("        \"{Folder}\"")),
				"the settings mirror carries the excluded folder {Folder}"
			);
		}
	}

	assert_eq!(
		crate::Exclusion::Render::Prettier(),
		Prettier,
		"the prettier mirror is deterministic"
	);

	assert_eq!(
		crate::Exclusion::Render::Rustfmt(),
		Rustfmt,
		"the rustfmt mirror is deterministic"
	);

	assert_eq!(
		crate::Exclusion::Render::Settings(),
		Settings,
		"the settings mirror is deterministic"
	);
}
