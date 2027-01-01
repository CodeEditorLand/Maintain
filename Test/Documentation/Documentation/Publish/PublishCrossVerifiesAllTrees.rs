//! # Test::Documentation::Documentation::Publish::PublishCrossVerifiesAllTrees: PublishCrossVerifiesAllTrees

#[test]
fn PublishCrossVerifiesAllTrees() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Land::Fn("documentation-publish-cross");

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

	let Cross = Publish::Cross::Fn(&At).expect("cross verify");

	assert!(Cross.Passed());

	assert_eq!(Cross.Verified, 3);

	Run::Verify(&At, &[], false).expect("full-scope verify");

	fs::write(
		Beta.Directory.join(Tree::Path).join("doc").join("extra.html"),
		"<p>extra</p>",
	)
	.expect("extra");

	let Cross = Publish::Cross::Fn(&At).expect("cross verify tampered");

	assert!(!Cross.Passed());

	assert!(Cross.Failures.iter().any(|Each| Each.Tree == "Beta"));

	assert_eq!(Cross.Verified, 2);

	assert!(Run::Verify(&At, &[], true).is_err());

	fs::remove_file(
		Beta.Directory.join(Tree::Path).join("doc").join("extra.html"),
	)
	.expect("remove extra");

	fs::write(
		Beta.Directory.join(Tree::Path).join("doc").join("_headers"),
		"/*\n  stale\n",
	)
	.expect("stale headers");

	let Cross = Publish::Cross::Fn(&At).expect("cross verify headers");

	assert!(!Cross.Passed());

	assert!(Cross.Failures.iter().any(|Each| Each.Tree == "Beta"));

	Header::Fn(&At, &Beta.Directory).expect("restore headers");

	let Index = At.join(Tree::Path).join("doc").join("index.html");

	let Page = fs::read_to_string(&Index).expect("aggregate index");

	let Tampered =
		Page.replace(&Publish::Host::Fn("Beta"), "https://example.invalid/");

	assert_ne!(Tampered, Page);

	fs::write(&Index, Tampered).expect("tamper aggregate index");

	let Cross = Publish::Cross::Fn(&At).expect("cross verify aggregate link");

	assert!(!Cross.Passed());

	assert!(Cross.Failures.iter().any(|Each| Each.Tree == "aggregate"));

	Render::Aggregate::Build(&At, &Aggregate, &Active)
		.expect("restore aggregate");

	let Manifest =
		Publish::Manifest::Fn(&At, &Aggregate).expect("restore manifest");

	assert!(Publish::Cache::Record(&At, &Manifest));

	let Gamma =
		crate::Support::Land::Element(&At, "Gamma", "pub fn gamma() {}\n");

	Header::Fn(&At, &Gamma.Directory).expect("policy");

	fs::write(
		Gamma.Directory.join(Tree::Path).join("doc").join("index.html"),
		format!("<p>{}</p>", Active),
	)
	.expect("index");

	let Cross = Publish::Cross::Fn(&At).expect("cross verify missing manifest");

	assert!(!Cross.Passed());

	assert!(Cross.Failures.iter().any(|Each| {
		Each.Tree == "Gamma" && Each.Cause == "publish manifest not recorded"
	}));

	assert!(Cross.Failures.iter().any(|Each| Each.Tree == "aggregate"));

	assert!(Cross.Failures.iter().any(|Each| {
		Each.Tree == "aggregate"
			&& Each.Cause.contains("aggregate index missing link")
	}));

	assert_eq!(Cross.Verified, 2);

	let _ = fs::remove_dir_all(&Gamma.Directory);

	let Pruned =
		Publish::Gc::Fn(&At, &["Alpha".to_string(), "Beta".to_string()]);

	assert_eq!(Pruned.Pruned_Trees, vec!["aggregate".to_string()]);

	let Cross = Publish::Cross::Fn(&At)
		.expect("cross verify aggregate manifest missing");

	assert!(!Cross.Passed());

	assert!(Cross.Failures.iter().any(|Each| {
		Each.Tree == "aggregate"
			&& Each.Cause == "publish manifest not recorded"
	}));

	let Manifest = Publish::Manifest::Fn(&At, &Aggregate)
		.expect("restore aggregate manifest");

	assert!(Publish::Cache::Record(&At, &Manifest));

	let Cross = Publish::Cross::Fn(&At)
		.expect("cross verify restored aggregate manifest");

	assert!(Cross.Passed());

	assert_eq!(Cross.Verified, 3);

	fs::remove_dir_all(At.join(Tree::Path)).expect("remove aggregate tree");

	let Cross =
		Publish::Cross::Fn(&At).expect("cross verify aggregate tree missing");

	assert!(!Cross.Passed());

	assert!(Cross.Failures.iter().any(|Each| {
		Each.Tree == "aggregate" && Each.Cause == "aggregate tree missing"
	}));

	assert_eq!(Cross.Verified, 2);

	fs::remove_dir_all(At.join("Element")).expect("remove element root");

	assert!(Publish::Cross::Fn(&At).is_err());

	let _ = fs::remove_dir_all(&At);
}

use std::{fs, path::Path};

use ::DocumentationCore::{Header, Scope, Tree};
use LibraryMaintain::Documentation::{Publish, Render, Run};
