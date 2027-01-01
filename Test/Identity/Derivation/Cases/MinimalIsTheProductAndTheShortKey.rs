//! # Test::Identity::Derivation::Cases::MinimalIsTheProductAndTheShortKey: Assert the minimal projection is `product/short-key`.

/// Assert the minimal projection is `product/short-key`.
#[test]
fn MinimalIsTheProductAndTheShortKey() {

	let Each = Cases()
		.into_iter()
		.find(|Each| Each.Name == "Minimal")
		.expect("the minimal case");

	assert_eq!(
		Render::Fn(
			Render::Projection::RenderProjection::Minimal,

			&Each.Identity,

			&Each.Build
		),

		"Maintain/957d875d139f"
	);
}

use Identity::Render;

use crate::Support::Cases::Fn as Cases;
