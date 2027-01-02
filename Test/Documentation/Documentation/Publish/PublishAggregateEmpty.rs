//! # Test::Documentation::Documentation::Publish::PublishAggregateEmpty: PublishAggregateEmpty

#[test]
fn PublishAggregateEmpty() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Land::Fn("documentation-publish-aggregate-empty");

	let _Environment = TestSupport::Environment::Cache::Fn(&At, true);

	Hosted::Stage::Reset();

	fs::create_dir_all(At.join("Element")).expect("element root");

	fs::create_dir_all(At.join(Tree::Path).join("doc")).expect("aggregate doc");

	let Aggregate = Scope::Struct {
		Name: Render::Aggregate::Const.to_string(),

		Directory: At.clone(),
	};

	let Active = Runtime::Command::Version::Fn("rustdoc", &["--version"]);

	let Active = Active.trim_start_matches("rustdoc ").trim().to_string();

	let Outcome = Render::Aggregate::Build(&At, &Aggregate, &Active)
		.expect("aggregate empty build");

	assert_eq!(Outcome.Code, 0);

	let Manifest =
		Publish::Manifest::Fn(&At, &Aggregate).expect("aggregate manifest");

	assert!(Manifest.Links.is_empty());

	assert_eq!(
		Manifest.Cache_Policy.HTML,
		Publish::Cache_Policy::HTML_Cache_Control
	);

	Publish::Verify::Fn(&At, &Aggregate, None).expect("verify empty aggregate");

	assert!(Publish::Cache::Record(&At, &Manifest));

	let Cross = Publish::Cross::Fn(&At).expect("cross empty aggregate");

	assert!(Cross.Passed());

	assert_eq!(Cross.Verified, 1);

	let Expected = Publish::Cache::Expected(&At, Render::Aggregate::Const)
		.expect("expected");

	Publish::Verify::Fn(&At, &Aggregate, Some(&Expected))
		.expect("verify recorded empty aggregate");

	let Gc = Render::Gc::Fn(&At, &["aggregate".to_string()])
		.expect("gc empty aggregate");

	assert_eq!(Gc.Pruned_Publish_Manifests, 0);

	assert_eq!(Gc.Pruned(), 0);

	assert!(Publish::Cache::Expected(&At, Render::Aggregate::Const).is_some());

	fs::create_dir_all(At.join("Documentation/GitHub")).expect("github docs");

	Hosted::Stage::Reset();

	let Docs = Publish::Cross::Fn(&At).expect("cross empty aggregate docs");

	assert!(!Docs.Passed());

	assert_eq!(Docs.Verified, 1);

	assert!(Docs.Failures.iter().any(|Each| Each.Tree == "docs"));

	let Records: Vec<Hosted::Stage::Record> = Hosted::Stage::Read()
		.into_iter()
		.filter(|Each| Each.Stage.starts_with("Maintain.Documentation.Publish"))
		.collect();

	assert!(Records.iter().any(|Each| {
		Each.Stage == "Maintain.Documentation.Publish.Docs" && !Each.Success
	}));

	assert!(
		!Records.iter().any(|Each| {
			Each.Stage == "Maintain.Documentation.Publish.Cross"
		})
	);

	let Report = LibraryMaintain::Performance::Metrics::Build::Fn(
		&LibraryMaintain::Performance::Metrics::Sample::Input::Struct {
			Stages: Records,

			..LibraryMaintain::Performance::Metrics::Sample::Input::Struct::default()
		},
	);

	let Documentation =
		Report.Documentation.as_ref().expect("documentation row");

	assert_eq!(Documentation.Publish_Failures, 1);

	assert_eq!(Documentation.Publish_Verified, 0);

	let Pruned = Publish::Gc::Fn(&At, &["Alpha".to_string()]);

	assert_eq!(Pruned.Pruned_Trees, vec!["aggregate".to_string()]);

	Hosted::Stage::Reset();

	let Missing_Manifest = Publish::Cross::Fn(&At)
		.expect("cross missing aggregate manifest and docs");

	assert!(!Missing_Manifest.Passed());

	assert_eq!(Missing_Manifest.Verified, 0);

	assert!(Missing_Manifest.Failures.iter().any(|Each| {
		Each.Tree == Render::Aggregate::Const
			&& Each.Cause == "publish manifest not recorded"
	}));

	assert!(Missing_Manifest.Failures.iter().any(|Each| Each.Tree == "docs"));

	let Records: Vec<Hosted::Stage::Record> = Hosted::Stage::Read()
		.into_iter()
		.filter(|Each| Each.Stage.starts_with("Maintain.Documentation.Publish"))
		.collect();

	assert!(Records.iter().any(|Each| {
		Each.Stage == "Maintain.Documentation.Publish.Cross" && !Each.Success
	}));

	assert!(Records.iter().any(|Each| {
		Each.Stage == "Maintain.Documentation.Publish.Docs" && !Each.Success
	}));

	let Report = LibraryMaintain::Performance::Metrics::Build::Fn(
		&LibraryMaintain::Performance::Metrics::Sample::Input::Struct {
			Stages: Records,

			..LibraryMaintain::Performance::Metrics::Sample::Input::Struct::default()
		},
	);

	let Documentation =
		Report.Documentation.as_ref().expect("documentation row");

	assert_eq!(Documentation.Publish_Failures, 2);

	assert_eq!(Documentation.Publish_Verified, 0);

	fs::remove_dir_all(At.join(Tree::Path)).expect("remove aggregate tree");

	Hosted::Stage::Reset();

	let Missing_Tree =
		Publish::Cross::Fn(&At).expect("cross missing aggregate tree and docs");

	assert!(!Missing_Tree.Passed());

	assert_eq!(Missing_Tree.Verified, 0);

	assert!(Missing_Tree.Failures.iter().any(|Each| {
		Each.Tree == Render::Aggregate::Const
			&& Each.Cause == "aggregate tree missing"
	}));

	assert!(Missing_Tree.Failures.iter().any(|Each| Each.Tree == "docs"));

	let Records: Vec<Hosted::Stage::Record> = Hosted::Stage::Read()
		.into_iter()
		.filter(|Each| Each.Stage.starts_with("Maintain.Documentation.Publish"))
		.collect();

	assert!(Records.iter().any(|Each| {
		Each.Stage == "Maintain.Documentation.Publish.Cross" && !Each.Success
	}));

	assert!(Records.iter().any(|Each| {
		Each.Stage == "Maintain.Documentation.Publish.Docs" && !Each.Success
	}));

	let Report = LibraryMaintain::Performance::Metrics::Build::Fn(
		&LibraryMaintain::Performance::Metrics::Sample::Input::Struct {
			Stages: Records,

			..LibraryMaintain::Performance::Metrics::Sample::Input::Struct::default()
		},
	);

	let Documentation =
		Report.Documentation.as_ref().expect("documentation row");

	assert_eq!(Documentation.Publish_Failures, 2);

	assert_eq!(Documentation.Publish_Verified, 0);

	let _ = fs::remove_dir_all(&At);
}

use std::fs;

use ::DocumentationCore::{Scope, Tree};
use LibraryMaintain::Documentation::{Publish, Render};
