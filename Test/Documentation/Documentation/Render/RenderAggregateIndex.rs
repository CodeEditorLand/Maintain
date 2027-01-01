//! # Test::Documentation::Documentation::Render::RenderAggregateIndex: RenderAggregateIndex

#[test]
fn RenderAggregateIndex() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Land::Fn("render-aggregate");

	let _Environment = TestSupport::Environment::Cache::Fn(&At, true);

	let Root = At.as_path();

	crate::Support::Land::Element(Root, "Alpha", "pub fn alpha() {}\n");

	crate::Support::Land::Element(Root, "Beta", "pub fn beta() {}\n");

	let Active = Runtime::Command::Version::Fn("rustdoc", &["--version"]);

	let Active = Active.trim_start_matches("rustdoc ").trim().to_string();

	fs::create_dir_all(Root.join(Tree::Path).join("doc"))
		.expect("aggregate doc directory");

	let Target = Scope::Struct {
		Name:Render::Aggregate::Const.to_string(),

		Directory:Root.to_path_buf(),
	};

	let Calls = AtomicUsize::new(0);

	let Input_Digest = Render::Aggregate::Input(Root).expect("aggregate input");

	let Cold =
		Step::Fn(Root, &Target, &Active, &Input_Digest, |Root, Target| {
			Calls.fetch_add(1, Ordering::SeqCst);

			Render::Aggregate::Build(Root, Target, &Active)
		})
		.expect("aggregate cold");

	assert_eq!(Cold.Cache, Cache_Status::Miss);

	assert_eq!(Cold.Why, Why_Rebuilt::Cold);

	assert_eq!(Calls.load(Ordering::SeqCst), 1);

	let Expected = Publish::Cache::Expected(Root, Render::Aggregate::Const)
		.expect("aggregate publish manifest");

	Publish::Verify::Fn(Root, &Target, Some(&Expected)).expect("aggregate publish verified");

	let Index = Root.join(Tree::Path).join("doc/index.html");

	let Page = fs::read_to_string(&Index).expect("aggregate index");

	assert!(Page.contains("https://rust.documentation.alpha.editor.land/"));

	assert!(Page.contains("https://rust.documentation.beta.editor.land/"));

	assert!(Page.contains(&Active));

	let Wanted = Policy::Fn(Root).expect("policy");

	let Written =
		fs::read_to_string(Root.join(Tree::Path).join("doc/_headers"))
			.expect("aggregate headers");

	assert_eq!(Written, Wanted);

	Verify::Fn(Root, std::slice::from_ref(&Target))
		.expect("aggregate tree is current");

	let Warm =
		Step::Fn(Root, &Target, &Active, &Input_Digest, |Root, Target| {
			Calls.fetch_add(1, Ordering::SeqCst);

			Render::Aggregate::Build(Root, Target, &Active)
		})
		.expect("aggregate warm");

	assert_eq!(Warm.Cache, Cache_Status::Hit);

	assert_eq!(Warm.Why, Why_Rebuilt::Current);

	assert_eq!(Calls.load(Ordering::SeqCst), 1);

	crate::Support::Land::Element(Root, "Gamma", "pub fn gamma() {}\n");

	let Added_Input = Render::Aggregate::Input(Root).expect("added input");

	assert_ne!(Added_Input, Input_Digest);

	let Added =
		Step::Fn(Root, &Target, &Active, &Added_Input, |Root, Target| {
			Calls.fetch_add(1, Ordering::SeqCst);

			Render::Aggregate::Build(Root, Target, &Active)
		})
		.expect("aggregate added");

	assert_eq!(Added.Cache, Cache_Status::Miss);

	assert_eq!(Added.Why, Why_Rebuilt::Input_Changed);

	assert_eq!(Calls.load(Ordering::SeqCst), 2);

	let Added_Page = fs::read_to_string(&Index).expect("added index");

	assert!(
		Added_Page.contains("https://rust.documentation.gamma.editor.land/")
	);

	fs::write(&Index, "<p>tampered</p>").expect("tamper index");

	let Restored =
		Step::Fn(Root, &Target, &Active, &Added_Input, |Root, Target| {
			Calls.fetch_add(1, Ordering::SeqCst);

			Render::Aggregate::Build(Root, Target, &Active)
		})
		.expect("aggregate restored");

	assert_eq!(Restored.Cache, Cache_Status::Miss);

	assert_eq!(Restored.Why, Why_Rebuilt::Output_Changed);

	assert_eq!(Calls.load(Ordering::SeqCst), 3);

	let Restored_Page = fs::read_to_string(&Index).expect("restored index");

	assert!(
		Restored_Page.contains("https://rust.documentation.alpha.editor.land/")
	);

	fs::remove_dir_all(Root.join("Element/Gamma")).expect("remove gamma tree");

	let Removed_Input = Render::Aggregate::Input(Root).expect("removed input");

	assert_ne!(Removed_Input, Added_Input);

	let Removed =
		Step::Fn(Root, &Target, &Active, &Removed_Input, |Root, Target| {
			Calls.fetch_add(1, Ordering::SeqCst);

			Render::Aggregate::Build(Root, Target, &Active)
		})
		.expect("aggregate removed");

	assert_eq!(Removed.Cache, Cache_Status::Miss);

	assert_eq!(Removed.Why, Why_Rebuilt::Input_Changed);

	assert_eq!(Calls.load(Ordering::SeqCst), 4);

	let Removed_Page = fs::read_to_string(&Index).expect("removed index");

	assert!(!Removed_Page.contains("https://rust.documentation.gamma.editor.land/"));

	assert!(Removed_Page.contains("https://rust.documentation.alpha.editor.land/"));

	let Expected = Publish::Cache::Expected(Root, Render::Aggregate::Const)
		.expect("removed aggregate publish manifest");

	Publish::Verify::Fn(Root, &Target, Some(&Expected)).expect("removed publish verified");

	let _ = fs::remove_dir_all(&At);
}

use std::{
	fs,
	sync::atomic::{AtomicUsize, Ordering},
};

use Hosted::Stage::{Cache_Status, Why_Rebuilt};
use ::DocumentationCore::{Policy, Scope, Tree};
use LibraryMaintain::Documentation::{Publish, Render, Verify};
use LibraryMaintain::Documentation::Render::Step;
