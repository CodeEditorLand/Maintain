//! # Test::Documentation::Documentation::Publish::PublishAggregateMissingHeaders: PublishAggregateMissingHeaders

#[test]
fn PublishAggregateMissingHeaders() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Land::Fn(
		"documentation-publish-aggregate-missing-headers",
	);

	let _Environment = TestSupport::Environment::Cache::Fn(&At, true);

	Hosted::Stage::Reset();

	let Alpha =
		crate::Support::Land::Element(&At, "Alpha", "pub fn alpha() {}\n");

	Header::Fn(&At, &Alpha.Directory).expect("alpha policy");

	fs::write(
		Alpha.Directory.join(Tree::Path).join("doc").join("index.html"),
		"<p>alpha</p>",
	)
	.expect("alpha index");

	let Active = Runtime::Command::Version::Fn("rustdoc", &["--version"]);

	let Active = Active.trim_start_matches("rustdoc ").trim().to_string();

	let Aggregate = Scope::Struct {
		Name: Render::Aggregate::Const.to_string(),

		Directory: At.clone(),
	};

	Render::Aggregate::Build(&At, &Aggregate, &Active).expect("aggregate");

	let Manifest =
		Publish::Manifest::Fn(&At, &Aggregate).expect("aggregate manifest");

	assert!(Publish::Cache::Record(&At, &Manifest));

	let Headers = At.join(Tree::Path).join("doc").join("_headers");

	fs::remove_file(&Headers).expect("remove aggregate headers");

	let Missing = Publish::Verify::Fn(&At, &Aggregate, None)
		.expect_err("missing aggregate headers");

	assert!(Missing.starts_with("_headers:"), "{Missing}");

	let Repaired = Render::Repair(&At, &Aggregate, &Active)
		.expect("render repair aggregate headers");

	assert!(Repaired.Repaired);

	assert!(Repaired.Recorded);

	assert!(Repaired.Success);

	let Expected = Publish::Cache::Expected(&At, Render::Aggregate::Const)
		.expect("aggregate expected");

	Publish::Verify::Fn(&At, &Aggregate, Some(&Expected))
		.expect("aggregate verified after header repair");

	fs::remove_file(&Headers).expect("remove aggregate headers again");

	let Pruned = Publish::Gc::Fn(&At, &["Alpha".to_string()]);

	assert_eq!(Pruned.Pruned_Trees, vec!["aggregate".to_string()]);

	assert!(Publish::Cache::Expected(&At, Render::Aggregate::Const).is_none());

	let Cold_Repaired = Render::Repair(&At, &Aggregate, &Active)
		.expect("cold aggregate missing headers repair");

	assert!(Cold_Repaired.Repaired);

	assert!(Cold_Repaired.Recorded);

	assert!(Cold_Repaired.Success);

	let Expected = Publish::Cache::Expected(&At, Render::Aggregate::Const)
		.expect("cold aggregate expected");

	Publish::Verify::Fn(&At, &Aggregate, Some(&Expected))
		.expect("cold aggregate verified after header repair");

	let Artifact =
		At.join(Tree::Path).join("doc").join("debug").join("cache.bin");

	fs::create_dir_all(Artifact.parent().expect("debug parent"))
		.expect("debug dir");

	fs::write(&Artifact, "cache").expect("artifact");

	let Artifact_Error =
		Publish::Verify::Fn(&At, &Aggregate, None).expect_err("cache artifact");

	assert!(
		Artifact_Error.contains("cache artifact in publish tree"),
		"{Artifact_Error}"
	);

	let Extra = Render::Repair(&At, &Aggregate, &Active)
		.expect("aggregate extra artifact repair");

	assert!(Extra.Repaired);

	assert!(!Extra.Recorded);

	assert!(Extra.Success);

	assert!(!Artifact.exists());

	Publish::Verify::Fn(&At, &Aggregate, Some(&Expected))
		.expect("aggregate verified after artifact removal");

	let Pruned = Publish::Gc::Fn(&At, &["Alpha".to_string()]);

	assert_eq!(Pruned.Pruned_Trees, vec!["aggregate".to_string()]);

	assert!(Publish::Cache::Expected(&At, Render::Aggregate::Const).is_none());

	fs::write(&Artifact, "cache").expect("artifact again");

	let Cold_Artifact = Render::Repair(&At, &Aggregate, &Active)
		.expect("cold aggregate artifact repair");

	assert!(Cold_Artifact.Repaired);

	assert!(Cold_Artifact.Recorded);

	assert!(Cold_Artifact.Success);

	assert!(!Artifact.exists());

	let Expected = Publish::Cache::Expected(&At, Render::Aggregate::Const)
		.expect("cold artifact expected");

	Publish::Verify::Fn(&At, &Aggregate, Some(&Expected))
		.expect("cold artifact verified after rebuild");

	let _ = fs::remove_dir_all(&At);
}

use std::{fs, path::Path};

use ::DocumentationCore::{Header, Scope, Tree};
use LibraryMaintain::Documentation::{Publish, Render};
