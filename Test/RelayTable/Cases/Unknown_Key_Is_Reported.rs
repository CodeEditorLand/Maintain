//! # Test::RelayTable::Cases::Unknown_Key_Is_Reported: Unknown_Key_Is_Reported

#[test]
fn Fn() {

	let Table = Relay::Record::Table::Struct {
		Entry:vec![Relay::Record::Entry::Struct {
			Key:"MainThreadMissingShape/$missing".to_string(),

			Method:"$missing".to_string(),

			Shape:"MainThreadMissingShape".to_string(),

			Wire:"fs.readFile".to_string(),
		}],

		ScmSurfaces:BTreeSet::new(),

		Ambiguous:BTreeSet::new(),
	};

	let Context = Relay::Source::MainContext::Struct {
		Methods:0,

		Shapes:BTreeMap::new(),
	};

	let mut Routes:BTreeSet<String> = BTreeSet::new();

	Routes.insert("fs.readFile".to_string());

	let Vocabulary = Relay::Check::Vocabulary::Struct {
		Channel:BTreeSet::new(),

		Claims:Vec::new(),

		Routes,
	};

	let Report = Relay::Check::Validate::Fn(&Table, &Context, &Vocabulary);

	assert!(Report.Resolved.is_empty());

	assert_eq!(
		Report.Unresolved,

		vec!["MainThreadMissingShape/$missing".to_string()]
	);

	assert!(Report.Dangling.is_empty());

	assert_eq!(Report.Evidence.len(), 1);

	assert_eq!(Report.Evidence[0].1, "Route:fs.readFile".to_string());
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use LibraryMaintain::Derive::Relay;
