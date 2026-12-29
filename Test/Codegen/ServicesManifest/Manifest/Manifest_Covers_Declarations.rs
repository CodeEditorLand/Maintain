//! # Test::Codegen::ServicesManifest::Manifest::Manifest_Covers_Declarations: The manifest rows and the committed declarations name the same interfaces

/// The manifest rows and the committed declarations name the same interfaces
/// and bag keys exactly once.
#[test]
fn Fn() {
	let (Root, Manifest) = crate::Support::Load::Fn();

	let Text = std::fs::read_to_string(Root.join(&Manifest.Source))
		.expect("Services.d.ts");

	let Declared = Services::Inspect::Interfaces::Fn(&Text);

	let Keys = Services::Inspect::BagKeys::Fn(&Text);

	assert_eq!(Declared.len(), 48, "Services.d.ts declares 48 interfaces");

	assert_eq!(
		Manifest.Interfaces.len(),
		Declared.len(),
		"manifest rows equal declared interfaces"
	);

	let Manifest_Names:BTreeSet<&str> =
		Manifest.Interfaces.iter().map(|Each| Each.Name.as_str()).collect();

	let Declared_Names:BTreeSet<&str> =
		Declared.iter().map(|Each| Each.as_str()).collect();

	assert_eq!(
		Manifest_Names.len(),
		Manifest.Interfaces.len(),
		"no duplicate rows"
	);

	assert_eq!(Declared_Names.len(), Declared.len(), "no duplicate interfaces");

	assert_eq!(
		Manifest_Names, Declared_Names,
		"manifest covers every interface"
	);

	let Bags:Vec<&Services::Record::Row::Struct> =
		Manifest.Interfaces.iter().filter(|Each| Each.Kind == "Bag").collect();

	assert_eq!(Bags.len(), 1, "exactly one bag row");

	let Bag_Names:BTreeSet<&str> =
		Bags[0].BagKeys.iter().map(|Each| Each.Name.as_str()).collect();

	let Key_Names:BTreeSet<&str> =
		Keys.iter().map(|Each| Each.as_str()).collect();

	assert_eq!(Bag_Names.len(), Bags[0].BagKeys.len(), "no duplicate bag keys");

	assert_eq!(Key_Names.len(), Keys.len(), "no duplicate declared keys");

	assert_eq!(Bag_Names, Key_Names, "bag keys cover every declared key");

	let Derived:BTreeSet<&str> = Manifest
		.Interfaces
		.iter()
		.filter(|Each| Each.Kind == "Derived")
		.map(|Each| Each.Name.as_str())
		.collect();

	assert_eq!(
		Derived,
		BTreeSet::from(["CelQuickDiffRegistration", "ShowMessageRequest"]),
		"derived rows"
	);
}

use std::collections::BTreeSet;

use ::Codegen::Generator::Services;
use ::Runtime::Root;
use LibraryMaintain::{Gate};
