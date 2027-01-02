//! # Test::Documentation::Documentation::Publish::PublishCrossMetrics: PublishCrossMetrics

#[test]
fn PublishCrossMetrics() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Land::Fn("documentation-publish-cross-metrics");

	let _Environment = TestSupport::Environment::Cache::Fn(&At, true);

	Hosted::Stage::Reset();

	let Alpha =
		crate::Support::Land::Element(&At, "Alpha", "pub fn alpha() {}\n");

	let Beta = crate::Support::Land::Element(&At, "Beta", "pub fn beta() {}\n");

	let Active = Runtime::Command::Version::Fn("rustdoc", &["--version"]);

	let Active = Active.trim_start_matches("rustdoc ").trim().to_string();

	for Target in [&Alpha, &Beta] {
		Header::Fn(&At, &Target.Directory).expect("policy");

		fs::write(
			Target.Directory.join(Tree::Path).join("doc").join("index.html"),
			format!("<p>{}</p>", Active),
		)
		.expect("index");

		let Manifest = Publish::Manifest::Fn(&At, Target).expect("manifest");

		assert!(Publish::Cache::Record(&At, &Manifest));
	}

	let Aggregate = Scope::Struct {
		Name: Render::Aggregate::Const.to_string(),

		Directory: At.clone(),
	};

	Render::Aggregate::Build(&At, &Aggregate, &Active).expect("aggregate");

	let Manifest =
		Publish::Manifest::Fn(&At, &Aggregate).expect("aggregate manifest");

	assert!(Publish::Cache::Record(&At, &Manifest));

	Hosted::Stage::Reset();

	let Cross = Publish::Cross::Fn(&At).expect("cross pass");

	assert!(Cross.Passed());

	let Records: Vec<Hosted::Stage::Record> = Hosted::Stage::Read()
		.into_iter()
		.filter(|Each| Each.Stage == "Maintain.Documentation.Publish.Cross")
		.collect();

	assert_eq!(Records.len(), 1);

	assert!(Records[0].Success);

	let Report = LibraryMaintain::Performance::Metrics::Build::Fn(
		&LibraryMaintain::Performance::Metrics::Sample::Input::Struct {
			Stages: Records,

			..LibraryMaintain::Performance::Metrics::Sample::Input::Struct::default()
		},
	);

	let Documentation =
		Report.Documentation.as_ref().expect("documentation row");

	assert_eq!(Documentation.Publish_Verified, 1);

	assert_eq!(Documentation.Publish_Failures, 0);

	let Row = Report
		.Stages
		.iter()
		.find(|Each| Each.Stage == "Maintain.Documentation.Publish.Cross")
		.expect("cross stage row");

	assert_eq!(Row.Runs, 1);

	assert_eq!(Row.Failed, 0);

	fs::write(
		Beta.Directory.join(Tree::Path).join("doc").join("extra.html"),
		"<p>extra</p>",
	)
	.expect("extra");

	Hosted::Stage::Reset();

	let Failed = Publish::Cross::Fn(&At).expect("cross fail");

	assert!(!Failed.Passed());

	let Records: Vec<Hosted::Stage::Record> = Hosted::Stage::Read()
		.into_iter()
		.filter(|Each| Each.Stage == "Maintain.Documentation.Publish.Cross")
		.collect();

	assert_eq!(Records.len(), 1);

	assert!(!Records[0].Success);

	let Report = LibraryMaintain::Performance::Metrics::Build::Fn(
		&LibraryMaintain::Performance::Metrics::Sample::Input::Struct {
			Stages: Records,

			..LibraryMaintain::Performance::Metrics::Sample::Input::Struct::default()
		},
	);

	let Documentation =
		Report.Documentation.as_ref().expect("documentation row");

	assert_eq!(Documentation.Publish_Verified, 0);

	assert_eq!(Documentation.Publish_Failures, 1);

	let Row = Report
		.Stages
		.iter()
		.find(|Each| Each.Stage == "Maintain.Documentation.Publish.Cross")
		.expect("cross stage row");

	assert_eq!(Row.Runs, 1);

	assert_eq!(Row.Failed, 1);

	fs::remove_file(
		Beta.Directory.join(Tree::Path).join("doc").join("extra.html"),
	)
	.expect("remove extra");

	for Target in [&Alpha, &Beta] {
		fs::write(
			Target.Directory.join(Tree::Path).join("doc").join("extra.html"),
			"<p>extra</p>",
		)
		.expect("multi extra");
	}

	Hosted::Stage::Reset();

	let Multi = Publish::Cross::Fn(&At).expect("cross multiple failures");

	assert!(!Multi.Passed());

	assert_eq!(Multi.Failures.len(), 2);

	let Records: Vec<Hosted::Stage::Record> = Hosted::Stage::Read()
		.into_iter()
		.filter(|Each| Each.Stage == "Maintain.Documentation.Publish.Cross")
		.collect();

	assert_eq!(Records.len(), 2);

	assert!(Records.iter().all(|Each| !Each.Success));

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

	for Target in [&Alpha, &Beta] {
		fs::remove_file(
			Target.Directory.join(Tree::Path).join("doc").join("extra.html"),
		)
		.expect("remove multi extra");
	}

	fs::create_dir_all(At.join("Documentation/GitHub")).expect("github docs");

	Hosted::Stage::Reset();

	let Docs = Publish::Cross::Fn(&At).expect("cross docs");

	assert!(!Docs.Passed());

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

	let Pruned =
		Publish::Gc::Fn(&At, &["Alpha".to_string(), "Beta".to_string()]);

	assert_eq!(Pruned.Pruned_Trees, vec!["aggregate".to_string()]);

	Hosted::Stage::Reset();

	let Both = Publish::Cross::Fn(&At).expect("cross aggregate and docs");

	assert!(!Both.Passed());

	assert!(Both.Failures.iter().any(|Each| {
		Each.Tree == Render::Aggregate::Const
			&& Each.Cause == "publish manifest not recorded"
	}));

	assert!(Both.Failures.iter().any(|Each| Each.Tree == "docs"));

	assert_eq!(Both.Verified, 2);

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

use std::{fs, path::Path};

use ::DocumentationCore::{Header, Scope, Tree};
use LibraryMaintain::Documentation::{Publish, Render};
