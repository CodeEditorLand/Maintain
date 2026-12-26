//! # Gate::Check::Surface::Track_Model_Check: The committed `Configuration/Generated/Rest/TrackModel.rs` equals a fresh
//!
//! ## Contract
//!
//! - `Fn`: The committed `Configuration/Generated/Rest/TrackModel.rs` equals a
//!   fresh
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Surface`; the parent module owns the shared
//!   contract.

/// The committed `Configuration/Generated/Rest/TrackModel.rs` equals a fresh
/// `Lower::Track::Pipeline::Emit::Fn::Fn` derivation rendered with the
/// documented `TrackModel.md` header and the shared
/// `Eliminate::Stage::Emit::Form::Fn` form stage.
pub fn Fn() -> Result<(), String> {

	let LandRoot =
		crate::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	let MountainRoot = LandRoot.join("Element/Mountain");

	let Text =
		crate::Build::Transaction::Mountain::Model::Emit::Track_Model_Text::Fn(
			&MountainRoot,
		)
		.map_err(|Each| format!("track model derive: {Each}"))?;

	let Committed = LandRoot
		.join("Element/Mountain/Configuration/Generated/Rest/TrackModel.rs");

	let Fresh =
		Eliminate::Stage::Emit::Form::Fn(&Committed, &Text, "Mountain Build")
			.map_err(|Each| format!("track model form: {Each}"))?;

	let Actual = std::fs::read(&Committed).map_err(|Each| {
		format!("track model committed {}: {Each}", Committed.display())
	})?;

	match Actual.as_slice() == Fresh.as_bytes() {
		true => Ok(()),

		false => {
			Err(format!(
				"Mountain Configuration/Generated/Rest/TrackModel.rs differs from \
			 the fresh Track derivation ({} committed bytes, {} fresh bytes); \
			 run `Maintain Build Mountain`",
				Actual.len(),

				Fresh.len()
			))
		},
	}
}
