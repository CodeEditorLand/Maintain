//! # Test::StageCache::Gate::GateStageCachesColdWarmAndExplainsChanges: Gate::Stage::Run caches cold/warm outcomes and enforces disabled and failed-outcome semantics.

/// Gate::Stage::Run caches cold/warm outcomes and enforces disabled and failed-outcome semantics.
#[test]
fn GateStageCachesColdWarmAndExplainsChanges() {
	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("gate");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Outcomes = || {
		vec![
			LibraryMaintain::Gate::Outcome::GateOutcomeRow {
				Name: String::from("Alpha"),

				Passed: true,

				Detail: String::from("ok"),
			},
			LibraryMaintain::Gate::Outcome::GateOutcomeRow {
				Name: String::from("Beta"),

				Passed: true,

				Detail: String::from("ok"),
			},
		]
	};

	// Canonical outcome codec round-trips tabs, newlines and length fields.
	let Edge = vec![LibraryMaintain::Gate::Outcome::GateOutcomeRow {
		Name: String::from("Edge"),

		Passed: false,

		Detail: String::from("a\tb\nc"),
	}];

	let Encoded = LibraryMaintain::Gate::Stage::Encode_Outcomes(&Edge);

	assert_eq!(
		LibraryMaintain::Gate::Stage::Decode_Outcomes(&Encoded)
			.expect("decode"),
		Edge
	);

	assert!(LibraryMaintain::Gate::Stage::Decode_Outcomes(b"bad").is_none());

	assert_eq!(
		LibraryMaintain::Gate::Stage::Digest_Outcomes(&Outcomes()),
		Hosted::Digest::Bytes::Fn(
			&LibraryMaintain::Gate::Stage::Encode_Outcomes(&Outcomes())
		)
	);

	let Config = LibraryMaintain::Gate::Stage::Configuration_Digest(&[
		("stage", "maintain-gate"),
		("schema", LibraryMaintain::Gate::Stage::Schema),
		("gate", "test"),
	]);

	let Bumped = LibraryMaintain::Gate::Stage::Configuration_Digest(&[
		("stage", "maintain-gate"),
		("schema", LibraryMaintain::Gate::Stage::Schema),
		("gate", "other"),
	]);

	let Calls = AtomicUsize::new(0);

	let Run = |Input: &str, Configuration: &str| {
		let Calls = &Calls;

		LibraryMaintain::Gate::Stage::Run(
			Root,
			"gate",
			Input,
			Configuration,
			|| {
				Calls.fetch_add(1, Ordering::Relaxed);

				Outcomes()
			},
		)
	};

	let (First, Cache, Why, Input_Digest, Output_Digest) =
		Run("input-1", &Config);

	assert_eq!(First, Outcomes());

	assert_eq!(Cache, Cache_Status::Miss);

	assert_eq!(Why, Why_Rebuilt::Cold);

	assert_eq!(Calls.load(Ordering::Relaxed), 1);

	assert_eq!(Input_Digest.as_deref(), Some("input-1"));

	assert!(Output_Digest.is_some());

	let (_, Marker) = Marker_For::Fn(Root, "maintain-gate", "gate")
		.expect("gate outcome marker");

	assert_eq!(Marker.Outputs.len(), 1);

	assert_eq!(
		Marker.Outputs[0].At,
		LibraryMaintain::Gate::Stage::Outcome_At("gate")
	);

	assert_eq!(Marker.Generator, LibraryMaintain::Gate::Stage::Generator());

	// Warm: the recorded outcome object verifies and the body is skipped.
	let (Second, Cache, Why, ..) = Run("input-1", &Config);

	assert_eq!(Second, Outcomes());

	assert_eq!(Cache, Cache_Status::Hit);

	assert_eq!(Why, Why_Rebuilt::Current);

	assert_eq!(Calls.load(Ordering::Relaxed), 1);

	// Input change: a new semantic input digest misses and records again.
	let (_, Cache, Why, ..) = Run("input-2", &Config);

	assert_eq!(Cache, Cache_Status::Miss);

	assert_eq!(Why, Why_Rebuilt::Input_Changed);

	assert_eq!(Calls.load(Ordering::Relaxed), 2);

	// Configuration change: the configuration digest enters the identity.
	let (_, Cache, Why, ..) = Run("input-2", &Bumped);

	assert_eq!(Cache, Cache_Status::Miss);

	assert_eq!(Why, Why_Rebuilt::Configuration_Changed);

	assert_eq!(Calls.load(Ordering::Relaxed), 3);

	// Removing the content-addressed outcome object misses with
	// Output_Missing and reruns the body.
	let (_, Marker) = Marker_For::Fn(Root, "maintain-gate", "gate")
		.expect("updated gate marker");

	Remove_Output_Object(Root, &Marker.Outputs[0]);

	let (_, Cache, Why, ..) = Run("input-2", &Bumped);

	assert_eq!(Cache, Cache_Status::Miss);

	assert_eq!(Why, Why_Rebuilt::Output_Missing);

	assert_eq!(Calls.load(Ordering::Relaxed), 4);

	let (_, Cache, ..) = Run("input-2", &Bumped);

	assert_eq!(Cache, Cache_Status::Hit);

	assert_eq!(Calls.load(Ordering::Relaxed), 4);

	// Failed outcomes are never recorded: the gate reruns instead of
	// replaying a failure.
	let Failed = LibraryMaintain::Gate::Stage::Run(
		Root,
		"failing",
		"input-1",
		&Config,
		|| {
			vec![LibraryMaintain::Gate::Outcome::GateOutcomeRow {
				Name: String::from("Broken"),

				Passed: false,

				Detail: String::from("refused"),
			}]
		},
	);

	assert_eq!(Failed.1, Cache_Status::Miss);

	assert_eq!(Failed.2, Why_Rebuilt::Cold);

	assert!(Failed.4.is_none());

	assert_eq!(Marker_Count::Fn(Root, "maintain-gate", "failing"), 0);

	// Disabled cache: the body runs, reports Uncached/Cache_Disabled and
	// writes no marker.
	let Disabled = Scratch_Temp("gate-disabled");

	let _Disabled_Environment = Environment::Cache::Fn(&Disabled.Root, false);

	let Disabled_Calls = AtomicUsize::new(0);

	let (_, Cache, Why, _, Output) = LibraryMaintain::Gate::Stage::Run(
		&Disabled.Root,
		"gate",
		"input-1",
		&Config,
		|| {
			Disabled_Calls.fetch_add(1, Ordering::Relaxed);

			Outcomes()
		},
	);

	assert_eq!(Cache, Cache_Status::Uncached);

	assert_eq!(Why, Why_Rebuilt::Cache_Disabled);

	assert_eq!(Disabled_Calls.load(Ordering::Relaxed), 1);

	assert!(Output.is_none());

	assert_eq!(Marker_Count::Fn(&Disabled.Root, "maintain-gate", "gate"), 0);
}

use std::sync::atomic::{AtomicUsize, Ordering};

use Hosted::Stage::Cache::{Marker, Output};
use Hosted::Stage::{Cache_Status, Why_Rebuilt};

use TestSupport::{
	Environment,
	Serial,
	Stage::{
		Capture,
		Marker_Count,
		Marker_For,
	},
};

use crate::Support::Common::Scratch_Temp::Fn as Scratch_Temp;
use crate::Support::Common::Remove_Output_Object::Fn as Remove_Output_Object;
