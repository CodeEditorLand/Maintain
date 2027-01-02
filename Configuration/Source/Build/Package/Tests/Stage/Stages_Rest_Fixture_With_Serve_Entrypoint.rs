//! # Build::Package::Tests::Stage::Stages_Rest_Fixture_With_Serve_Entrypoint: stage materializes the Rest fixture with its serve entrypoint

/// Stage materializes the Rest fixture with its serve entrypoint.
#[test]
fn Stages_Rest_Fixture_With_Serve_Entrypoint() {
	let Temp = Temp::New("stage-rest");

	let (Source, Plan) = Rest_Stage_Source(&Temp, "rest");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let Staged = Stage::Stage_Source(&Source, &Plan).expect("stage Rest");

	assert!(Staged.Verification.Verified, "{:?}", Staged.Verification.Errors);

	assert_eq!(Staged.Manifest.Source, "Rest");

	assert_eq!(Staged.Manifest.Map_Kind, "restTree");

	assert_eq!(Staged.Manifest.Executable, None);

	assert_eq!(Staged.Manifest.HTTP_Entrypoint.as_deref(), Some("serve.js"));

	assert!(Staged.Manifest.HTTP_Entrypoint_Present);

	assert!(Package_Root.join("app/serve.js").is_file());

	assert!(Package_Root.join("app/out/main.js").is_file());

	assert!(Package_Root.join("app/extensions/git/package.json").is_file());

	assert!(Package_Root.join("app/product.json").is_file());

	assert!(Package_Root.join("app").join(&Source.Node.Name).is_file());
}

use std::path::PathBuf;

use crate::Build::Package::Stage;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Rest_Stage_Source::Fn as Rest_Stage_Source;
