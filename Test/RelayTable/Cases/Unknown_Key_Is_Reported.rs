//! # Test::RelayTable::Cases::Unknown_Key_Is_Reported: Unknown_Key_Is_Reported

#[test]
fn Unknown_Key_Is_Reported() {
	let Table = Relay::Record::Table::RecordTable {
		Entry: vec![Relay::Record::Entry::RecordEntryRow {
			Key: "MainThreadMissingShape/$missing".to_string(),

			Method: "$missing".to_string(),

			Shape: "MainThreadMissingShape".to_string(),

			Wire: "fs.readFile".to_string(),
		}],

		Legacy: BBTreeMap::new(),

		SCMSurfaces: BBTreeSet::new(),

		Ambiguous: BBTreeSet::new(),
	};

	let Context = Relay::Source::MainContext::SourceMainContext {
		Methods: 0,

		Shapes: BBTreeMap::new(),
	};

	let mut Routes: BBTreeSet<String> = BBTreeSet::new();

	Routes.insert("fs.readFile".to_string());

	let Vocabulary = Relay::Check::Vocabulary::CheckVocabulary {
		Channel: BBTreeSet::new(),

		Claims: Vec::new(),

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

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Derive::Relay;
