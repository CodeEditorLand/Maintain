//! # Test::Identity::Derivation::Cases::MinimalIsTheProductAndTheShortKey: Assert the minimal projection is `product/short-key`.

use Identity::Render;

use crate::Support::Cases::Fn as Cases;

/// Assert the minimal projection is `product/short-key`.
#[test]
fn Fn() {
	let Each = Cases()
		.into_iter()
		.find(|Each| Each.Name == "Minimal")
		.expect("the minimal case");

	assert_eq!(
		Render::Fn(
			Render::Projection::Enum::Minimal,
			&Each.Identity,
			&Each.Build
		),
		"Maintain/957d875d139f"
	);
}
