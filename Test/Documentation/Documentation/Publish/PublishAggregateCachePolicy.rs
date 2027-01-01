//! # Test::Documentation::Documentation::Publish::PublishAggregateCachePolicy: PublishAggregateCachePolicy

#[test]
fn PublishAggregateCachePolicy() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Land::Fn("documentation-publish-aggregate-policy");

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

	assert_eq!(
		Manifest.Cache_Policy.HTML,
		Publish::Cache_Policy::HTML_Cache_Control
	);

	assert_eq!(
		Manifest
			.Links
			.iter()
			.map(|Each| Each.Name.as_str())
			.collect::<Vec<_>>(),
		vec!["Alpha", "Beta"]
	);

	assert!(Publish::Cache::Record(&At, &Manifest));

	let Cross = Publish::Cross::Fn(&At).expect("cross");

	assert!(Cross.Passed());

	assert_eq!(Cross.Verified, 3);

	let Alpha_Expected =
		Publish::Cache::Expected(&At, "Alpha").expect("alpha expected");

	let Beta_Expected =
		Publish::Cache::Expected(&At, "Beta").expect("beta expected");

	let Aggregate_Expected =
		Publish::Cache::Expected(&At, Render::Aggregate::Const)
			.expect("aggregate expected");

	assert!(Publish::Cache::Current(&At, &Alpha_Expected));

	assert!(Publish::Cache::Current(&At, &Beta_Expected));

	assert!(Publish::Cache::Current(&At, &Aggregate_Expected));

	assert_ne!(Alpha_Expected.Cache_Key, Beta_Expected.Cache_Key);

	assert_ne!(Alpha_Expected.Cache_Key, Aggregate_Expected.Cache_Key);

	assert_ne!(Beta_Expected.Cache_Key, Aggregate_Expected.Cache_Key);

	let mut Changed_Links = Aggregate_Expected.clone();

	Changed_Links.Links[0].URL = "https://example.invalid/".to_string();

	assert_ne!(
		Publish::Manifest::Cache_Key(&Changed_Links),
		Aggregate_Expected.Cache_Key
	);

	let Policy_Text = Policy::Fn(&At).expect("policy text");

	for Manifest in [&Alpha_Expected, &Beta_Expected, &Aggregate_Expected] {
		assert_eq!(Manifest.Headers, Policy_Text);
	}

	let mut Tampered_Links = Aggregate_Expected.clone();

	Tampered_Links.Links[0].URL = "https://example.invalid/".to_string();

	assert!(
		Publish::Verify::Fn(&At, &Aggregate, Some(&Tampered_Links)).is_err()
	);

	let Headers_Path = At.join(Tree::Path).join("doc").join("_headers");

	fs::write(&Headers_Path, "/*\n  stale\n").expect("stale aggregate headers");

	assert!(Publish::Verify::Fn(&At, &Aggregate, None).is_err());

	let Cross = Publish::Cross::Fn(&At).expect("cross stale aggregate headers");

	assert!(!Cross.Passed());

	assert!(
		Cross.Failures.iter().any(|Each| Each.Tree == Render::Aggregate::Const)
	);

	let Restored = Active.clone();

	let Repaired = Publish::Repair::Fn(
		&At,
		&Aggregate,
		move |Root: &Path,
		      Target: &Scope::Struct|
		      -> Type<Render::Outcome::Struct> {
			Header::Fn(Root, &Target.Directory)
				.expect("restore aggregate headers");

			Render::Aggregate::Build(Root, Target, &Restored)
		},
	)
	.expect("repair aggregate headers");

	assert!(Repaired.Repaired);

	assert!(Repaired.Recorded);

	assert!(Repaired.Success);

	let Expected = Publish::Cache::Expected(&At, Render::Aggregate::Const)
		.expect("aggregate expected");

	Publish::Verify::Fn(&At, &Aggregate, Some(&Expected))
		.expect("aggregate verified after header repair");

	let Cross = Publish::Cross::Fn(&At).expect("cross after header repair");

	assert!(Cross.Passed());

	assert_eq!(Cross.Verified, 3);

	let Index = At.join(Tree::Path).join("doc").join("index.html");

	let Page = fs::read_to_string(&Index).expect("aggregate index");

	let Tampered =
		Page.replace(&Publish::Host::Fn("Beta"), "https://example.invalid/");

	assert_ne!(Tampered, Page);

	fs::write(&Index, Tampered).expect("tamper aggregate index");

	let Cross =
		Publish::Cross::Fn(&At).expect("cross tampered aggregate index");

	assert!(!Cross.Passed());

	assert!(
		Cross.Failures.iter().any(|Each| Each.Tree == Render::Aggregate::Const)
	);

	let Repaired = Render::Repair(&At, &Aggregate, &Active)
		.expect("render repair aggregate index");

	assert!(Repaired.Repaired);

	assert!(Repaired.Recorded);

	assert!(Repaired.Success);

	let Cross = Publish::Cross::Fn(&At).expect("cross after index repair");

	assert!(Cross.Passed());

	assert_eq!(Cross.Verified, 3);

	let Pruned =
		Publish::Gc::Fn(&At, &["Alpha".to_string(), "Beta".to_string()]);

	assert_eq!(Pruned.Pruned_Trees, vec!["aggregate".to_string()]);

	let Cross =
		Publish::Cross::Fn(&At).expect("cross aggregate manifest pruned");

	assert!(!Cross.Passed());

	assert!(Cross.Failures.iter().any(|Each| {
		Each.Tree == Render::Aggregate::Const
			&& Each.Cause == "publish manifest not recorded"
	}));

	let Re_Recorded = Render::Repair(&At, &Aggregate, &Active)
		.expect("render repair aggregate manifest");

	assert!(!Re_Recorded.Repaired);

	assert!(Re_Recorded.Recorded);

	assert!(Re_Recorded.Success);

	let Cross =
		Publish::Cross::Fn(&At).expect("cross after aggregate re-record");

	assert!(Cross.Passed());

	assert_eq!(Cross.Verified, 3);

	fs::remove_dir_all(&Beta.Directory).expect("remove beta tree");

	let Cross = Publish::Cross::Fn(&At).expect("cross removed beta tree");

	assert!(!Cross.Passed());

	assert!(
		Cross.Failures.iter().any(|Each| Each.Tree == Render::Aggregate::Const)
	);

	let Pruned =
		Publish::Gc::Fn(&At, &["Alpha".to_string(), "aggregate".to_string()]);

	assert_eq!(Pruned.Pruned_Trees, vec!["Beta".to_string()]);

	assert!(Publish::Cache::Expected(&At, "Beta").is_none());

	let Rebuilt = Render::Repair(&At, &Aggregate, &Active)
		.expect("render repair aggregate after beta removal");

	assert!(Rebuilt.Repaired);

	assert!(Rebuilt.Recorded);

	assert!(Rebuilt.Success);

	let Cross =
		Publish::Cross::Fn(&At).expect("cross after beta removal repair");

	assert!(Cross.Passed());

	assert_eq!(Cross.Verified, 2);

	let Extra_Path = At.join(Tree::Path).join("doc").join("extra.html");

	fs::write(&Extra_Path, "<p>extra</p>").expect("aggregate extra");

	let Extra = Render::Repair(&At, &Aggregate, &Active)
		.expect("render repair aggregate extra");

	assert!(Extra.Repaired);

	assert!(!Extra.Recorded);

	assert!(Extra.Success);

	assert!(!Extra_Path.exists());

	let Cross =
		Publish::Cross::Fn(&At).expect("cross after aggregate extra repair");

	assert!(Cross.Passed());

	assert_eq!(Cross.Verified, 2);

	let Invalid =
		crate::Support::Land::Element(&At, "Bad.Name", "pub fn bad() {}\n");

	let Invalid_Error = Publish::Manifest::Fn(&At, &Aggregate)
		.expect_err("invalid element host");

	assert!(
		Invalid_Error.contains("invalid publish tree name"),
		"{Invalid_Error}"
	);

	let _ = Invalid;

	let _ = fs::remove_dir_all(&At);
}

use std::{fs, path::Path};

use ::Generator::Runtime::Error::Result::Type;
use ::DocumentationCore::{Header, Policy, Scope, Tree};
use LibraryMaintain::Documentation::{Publish, Render};
