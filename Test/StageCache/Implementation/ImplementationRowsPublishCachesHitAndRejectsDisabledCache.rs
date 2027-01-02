//! # Test::StageCache::Implementation::ImplementationRowsPublishCachesHitAndRejectsDisabledCache: Implementation::Derive::Rows::Publish hits by marker and runs the body when the cache is disabled.

/// Implementation::Derive::Rows::Publish hits by marker and runs the body when the cache is disabled.
#[test]
fn ImplementationRowsPublishCachesHitAndRejectsDisabledCache() {
	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("implementation");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Store = Store_Path(Root);

	Store::Lifecycle::Event::Write(&Store, &[]).expect("create fact store");

	Store::Derived::Replace::Fn(
		&Store,
		Store::Derived::Kind::DerivedKindEnum::ImplementationState,
		&[Implementation_Row()],
	)
	.expect("seed implementation output");

	let Identity = Implementation::Declared::Identity(Root, &[])
		.expect("implementation identity");

	let Outputs = Generator::Provenance::Digest::Declared::Outputs::Fn(
		Root,
		&[Implementation::Declared::Output],
	);

	let Marker = Marker::New(
		Implementation::Declared::Stage,
		&Identity,
		&Digest_Outputs(&Outputs),
		Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager_Of(Root),
		Root,
		&Identity,
		&Marker
	));

	Capture::Clear::Fn();

	assert_eq!(
		Implementation::Derive::Rows::Publish(Root, &[]).expect("hit publish"),
		0
	);

	let Hit = Capture::Last::Fn(Implementation::Declared::Stage);

	Assert_Stage(&Hit, Cache_Status::Hit, Why_Rebuilt::Current, false);

	let (Marker_Identity, Recorded) = Marker_For::Fn(
		Root,
		Implementation::Declared::Namespace,
		Implementation::Declared::Name,
	)
	.expect("implementation marker");

	assert_eq!(
		Recorded.Generator,
		Implementation::Declared::Generator().expect("generator")
	);

	assert_eq!(
		Probe_Why::Fn(
			Root,
			&Bumped_Generator::Fn(&Marker_Identity),
			|Outputs| {
				Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
					Root, Outputs,
				)
			}
		),
		(Cache_Status::Miss, Why_Rebuilt::Generator_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(
			Root,
			&Bumped_Configuration::Fn(&Marker_Identity),
			|Outputs| {
				Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
					Root, Outputs,
				)
			}
		),
		(Cache_Status::Miss, Why_Rebuilt::Configuration_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Input::Fn(&Marker_Identity), |Outputs| {
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		}),
		(Cache_Status::Miss, Why_Rebuilt::Input_Changed)
	);

	// Cache disabled: the probe reports Uncached/Cache_Disabled, the stage
	// runs its body (the synthetic root then fails derivation) instead of
	// accepting the hit, and the recorded marker is left untouched.
	{
		let _Disabled = Environment::Set::Fn("LAND_REACTOR_BUILD", Some("0"));

		Capture::Clear::Fn();

		assert!(Implementation::Derive::Rows::Publish(Root, &[]).is_err());

		let Disabled = Capture::Last::Fn(Implementation::Declared::Stage);

		assert_eq!(Disabled.Cache, Cache_Status::Uncached);

		assert!(!Disabled.Success);
	}

	let (After, _) = Marker_For::Fn(
		Root,
		Implementation::Declared::Namespace,
		Implementation::Declared::Name,
	)
	.expect("marker after disabled run");

	assert_eq!(After, Marker_Identity);

	// A fresh root with the cache disabled never records a marker.
	let Fresh = Scratch_Temp("implementation-disabled");

	let _Fresh_Environment = Environment::Cache::Fn(&Fresh.Root, false);

	Store::Lifecycle::Event::Write(&Store_Path(&Fresh.Root), &[])
		.expect("create fresh fact store");

	assert!(Implementation::Derive::Rows::Publish(&Fresh.Root, &[]).is_err());

	assert_eq!(
		Marker_Count::Fn(
			&Fresh.Root,
			Implementation::Declared::Namespace,
			Implementation::Declared::Name
		),
		0
	);
}

use Hosted::Stage::Cache::{Digest_Outputs, Identity, Manager_Of, Marker};
use Hosted::Stage::{Cache_Status, Why_Rebuilt};

use TestSupport::{
	Environment,
	Serial,
	Stage::{
		Bumped_Configuration,
		Bumped_Generator,
		Bumped_Input,
		Capture,
		Marker_Count,
		Marker_For,
		Probe_Why,
	},
};

use crate::Support::Common::Scratch_Temp::Fn as Scratch_Temp;
use crate::Support::Common::Store_Path::Fn as Store_Path;
use crate::Support::Common::Assert_Stage::Fn as Assert_Stage;
use crate::Support::Implementation::Implementation_Row::Fn as Implementation_Row;
