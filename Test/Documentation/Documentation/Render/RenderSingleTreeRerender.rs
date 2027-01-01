//! # Test::Documentation::Documentation::Render::RenderSingleTreeRerender: RenderSingleTreeRerender

#[test]
fn RenderSingleTreeRerender() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Land::Fn("render-single-tree");

	let _Environment = TestSupport::Environment::Cache::Fn(&At, true);

	let Root = At.as_path();

	let Alpha =
		crate::Support::Land::Element(Root, "Alpha", "pub fn alpha() {}\n");

	let Beta =
		crate::Support::Land::Element(Root, "Beta", "pub fn beta() {}\n");

	let Alpha_Manager = Crate::Manager(&Alpha);

	let Beta_Manager = Crate::Manager(&Beta);

	assert_ne!(Alpha_Manager.Root(), Beta_Manager.Root());

	assert_eq!(
		Alpha_Manager.Root().to_path_buf(),
		Alpha.Directory.join(Tree::Path).join("debug").join("doc-cache")
	);
	
	assert_eq!(
		Beta_Manager.Root().to_path_buf(),
		Beta.Directory.join(Tree::Path).join("debug").join("doc-cache")
	);

	let Alpha_Limits = Alpha_Manager.Policy().Limits;

	assert_eq!(Alpha_Limits.Max_Entries, 0);

	assert_eq!(Alpha_Limits.Max_Bytes, None);

	assert_eq!(Alpha_Limits.Max_Age, None);

	let Active = "1.0.0-nightly (test)";

	let Alpha_Calls = AtomicUsize::new(0);

	let Beta_Calls = AtomicUsize::new(0);

	let Alpha_Input = Input::Fn(Root, &Alpha).expect("alpha input");

	let Beta_Input = Input::Fn(Root, &Beta).expect("beta input");

	assert_ne!(Alpha_Input, Beta_Input);

	let Alpha_Cold =
		Step::Fn(Root, &Alpha, Active, &Alpha_Input, |Root, Target| {
			crate::Support::Land::Fake(Root, Target, Active, &Alpha_Calls)
		})
		.expect("alpha cold");

	let Beta_Cold =
		Step::Fn(Root, &Beta, Active, &Beta_Input, |Root, Target| {
			crate::Support::Land::Fake(Root, Target, Active, &Beta_Calls)
		})
		.expect("beta cold");

	assert_eq!(Alpha_Cold.Cache, Cache_Status::Miss);

	assert_eq!(Alpha_Cold.Why, Why_Rebuilt::Cold);

	assert_eq!(Beta_Cold.Cache, Cache_Status::Miss);

	assert_eq!(Beta_Cold.Why, Why_Rebuilt::Cold);

	assert_eq!(Alpha_Calls.load(Ordering::SeqCst), 1);

	assert_eq!(Beta_Calls.load(Ordering::SeqCst), 1);

	let Alpha_Warm =
		Step::Fn(Root, &Alpha, Active, &Alpha_Input, |Root, Target| {
			crate::Support::Land::Fake(Root, Target, Active, &Alpha_Calls)
		})
		.expect("alpha warm");

	let Beta_Warm =
		Step::Fn(Root, &Beta, Active, &Beta_Input, |Root, Target| {
			crate::Support::Land::Fake(Root, Target, Active, &Beta_Calls)
		})
		.expect("beta warm");

	assert_eq!(Alpha_Warm.Cache, Cache_Status::Hit);

	assert_eq!(Beta_Warm.Cache, Cache_Status::Hit);

	assert_eq!(Alpha_Calls.load(Ordering::SeqCst), 1);

	assert_eq!(Beta_Calls.load(Ordering::SeqCst), 1);

	fs::write(
		Alpha.Directory.join("Configuration/Source/Library.rs"),
		"pub fn alpha() -> u32 { 2 }\n",
	)
	.expect("changed alpha source");

	let Alpha_Changed = Input::Fn(Root, &Alpha).expect("alpha changed input");

	let Beta_Current = Input::Fn(Root, &Beta).expect("beta current input");

	assert_ne!(Alpha_Changed, Alpha_Input);

	assert_eq!(Beta_Current, Beta_Input);

	let Beta_Reused =
		Step::Fn(Root, &Beta, Active, &Beta_Current, |Root, Target| {
			crate::Support::Land::Fake(Root, Target, Active, &Beta_Calls)
		})
		.expect("beta reused");

	assert_eq!(Beta_Reused.Cache, Cache_Status::Hit);

	assert_eq!(Beta_Reused.Why, Why_Rebuilt::Current);

	assert_eq!(Beta_Calls.load(Ordering::SeqCst), 1);

	let Alpha_Rerendered =
		Step::Fn(Root, &Alpha, Active, &Alpha_Changed, |Root, Target| {
			crate::Support::Land::Fake(Root, Target, Active, &Alpha_Calls)
		})
		.expect("alpha rerendered");

	assert_eq!(Alpha_Rerendered.Cache, Cache_Status::Miss);

	assert_eq!(Alpha_Rerendered.Why, Why_Rebuilt::Input_Changed);

	assert_eq!(Alpha_Calls.load(Ordering::SeqCst), 2);

	assert_eq!(Beta_Calls.load(Ordering::SeqCst), 1);

	let _ = fs::remove_dir_all(&At);
}

use std::{
	fs,
	sync::atomic::{AtomicUsize, Ordering},
};

use Hosted::Stage::{Cache_Status, Why_Rebuilt};
use LibraryMaintain::Documentation::Render::{Crate, Input, Step};
use ::DocumentationCore::Tree;
