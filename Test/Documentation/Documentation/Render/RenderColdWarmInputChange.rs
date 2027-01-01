//! # Test::Documentation::Documentation::Render::RenderColdWarmInputChange: RenderColdWarmInputChange

#[test]
fn RenderColdWarmInputChange() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Land::Fn("render-cold-warm");

	let _Environment = TestSupport::Environment::Cache::Fn(&At, true);

	let Root = At.as_path();

	let Target =
		crate::Support::Land::Element(Root, "Alpha", "pub fn alpha() {}\n");

	let Active = "1.0.0-nightly (test)";

	let Calls = AtomicUsize::new(0);

	let Input_Digest = Input::Fn(Root, &Target).expect("input digest");

	let Cold =
		Step::Fn(Root, &Target, Active, &Input_Digest, |Root, Target| {
			crate::Support::Land::Fake(Root, Target, Active, &Calls)
		})
		.expect("cold render");

	assert_eq!(Cold.Cache, Cache_Status::Miss);

	assert_eq!(Cold.Why, Why_Rebuilt::Cold);

	assert_eq!(Cold.Input_Digest, Input_Digest);

	assert!(Cold.Output_Digest.is_some());

	assert_eq!(Calls.load(Ordering::SeqCst), 1);

	let Cold_Record = Hosted::Stage::Read()
		.into_iter()
		.rev()
		.find(|Each| Each.Stage == "Maintain.Documentation.Alpha")
		.expect("cold stage record");

	assert_eq!(Cold_Record.Cache, Cache_Status::Miss);

	assert_eq!(Cold_Record.Why_Rebuilt, Why_Rebuilt::Cold);

	let Warm =
		Step::Fn(Root, &Target, Active, &Input_Digest, |Root, Target| {
			crate::Support::Land::Fake(Root, Target, Active, &Calls)
		})
		.expect("warm render");

	assert_eq!(Warm.Cache, Cache_Status::Hit);

	assert_eq!(Warm.Why, Why_Rebuilt::Current);

	assert_eq!(Warm.Output_Digest, Cold.Output_Digest);

	assert_eq!(Calls.load(Ordering::SeqCst), 1);

	let Warm_Record = Hosted::Stage::Read()
		.into_iter()
		.rev()
		.find(|Each| Each.Stage == "Maintain.Documentation.Alpha")
		.expect("warm stage record");

	assert_eq!(Warm_Record.Cache, Cache_Status::Hit);

	assert_eq!(Warm_Record.Why_Rebuilt, Why_Rebuilt::Current);

	let Source = Target.Directory.join("Configuration/Source/Library.rs");

	fs::write(&Source, "pub fn alpha() -> u32 { 1 }\n")
		.expect("changed source");

	let Changed_Input = Input::Fn(Root, &Target).expect("changed input digest");

	assert_ne!(Changed_Input, Input_Digest);

	let Input_Changed =
		Step::Fn(Root, &Target, Active, &Changed_Input, |Root, Target| {
			crate::Support::Land::Fake(Root, Target, Active, &Calls)
		})
		.expect("input-changed render");

	assert_eq!(Input_Changed.Cache, Cache_Status::Miss);

	assert_eq!(Input_Changed.Why, Why_Rebuilt::Input_Changed);

	assert_eq!(Calls.load(Ordering::SeqCst), 2);

	fs::write(
		Target.Directory.join(Tree::Path).join("doc/index.html"),
		"<p>tampered</p>",
	)
	.expect("tampered index");

	let Output_Changed =
		Step::Fn(Root, &Target, Active, &Changed_Input, |Root, Target| {
			crate::Support::Land::Fake(Root, Target, Active, &Calls)
		})
		.expect("output-changed render");

	assert_eq!(Output_Changed.Cache, Cache_Status::Miss);

	assert_eq!(Output_Changed.Why, Why_Rebuilt::Output_Changed);

	assert_eq!(Calls.load(Ordering::SeqCst), 3);

	let Policy_File = Root
		.join("Element/Maintain/DocumentationCore/Source/_headers");

	fs::create_dir_all(Policy_File.parent().expect("policy parent"))
		.expect("policy directory");

	fs::write(&Policy_File, "/*\n  X-Test: one\n").expect("policy");

	let Policy_Changed =
		Step::Fn(Root, &Target, Active, &Changed_Input, |Root, Target| {
			crate::Support::Land::Fake(Root, Target, Active, &Calls)
		})
		.expect("policy-changed render");

	assert_eq!(Policy_Changed.Cache, Cache_Status::Miss);

	assert_eq!(Policy_Changed.Why, Why_Rebuilt::Configuration_Changed);

	assert_eq!(Calls.load(Ordering::SeqCst), 4);

	let _ = fs::remove_dir_all(&At);
}

use std::{
	fs,
	sync::atomic::{AtomicUsize, Ordering},
};

use Hosted::Stage::{Cache_Status, Why_Rebuilt};
use ::DocumentationCore::Tree;
use LibraryMaintain::Documentation::Render::{Input, Step};
