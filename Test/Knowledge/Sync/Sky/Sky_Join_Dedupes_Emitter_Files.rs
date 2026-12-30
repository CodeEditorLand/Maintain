//! # Test::Knowledge::Sync::Sky::Sky_Join_Dedupes_Emitter_Files: `Join` folds duplicate call sites from one file into a single emitter entry.

/// `Join` folds duplicate call sites from one file into a single emitter entry.
#[test]
fn Fn() {
	let Emits = vec![
		SkyChannel::Project::Emit::Struct {
			Name:"sky://fixture/dedupe".to_string(),

			File:"A.rs".to_string(),
		},
		SkyChannel::Project::Emit::Struct {
			Name:"sky://fixture/dedupe".to_string(),

			File:"A.rs".to_string(),
		},
		SkyChannel::Project::Emit::Struct {
			Name:"sky://fixture/dedupe".to_string(),

			File:"B.rs".to_string(),
		},
	];

	let Rows = SkyChannel::Extract::Join::Fn(&Emits, &[]);

	assert_eq!(Rows.len(), 1);

	assert_eq!(Rows[0].Name, "sky://fixture/dedupe");

	assert_eq!(
		Rows[0].EmittedFrom,
		vec!["A.rs".to_string(), "B.rs".to_string()]
	);

	assert!(!Rows[0].ListenedFromSky);
}

use std::path::PathBuf;

use ::DeriveChannel::{Channel::{Extract, Extract::RouteTable}, Stub};
use ::DeriveHandler::{Handler};
use ::DeriveSkyChannel::{SkyChannel};
use ::Derive::{Define};
