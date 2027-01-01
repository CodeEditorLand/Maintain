//! # Test::Identity::Derivation::Cases::VersionIsAShortProjection: Assert the version projection uses the short build key prefix.

/// Assert the version projection uses the short build key prefix.
#[test]
fn VersionIsAShortProjection() {

	let Each = Cases()
		.into_iter()
		.find(|Each| Each.Name == "Minimal")
		.expect("the minimal case");

	assert_eq!(
		Render::Fn(
			Render::Projection::RenderProjection::Version,

			&Each.Identity,

			&Each.Build,
		),

		"0.0.1+Build.957d875d139f"
	);

	assert!(Each.Build.Text().starts_with("957d875d139f"));
}

use Identity::Render;

use crate::Support::Cases::Fn as Cases;
