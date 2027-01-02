//! # Gate::Check::Surface::Checks::Track_Model_Check: the committed `TrackModel.rs` equals a fresh `Lower::Track` derivation
//!
//! ## Contract
//!
//! - `Fn`: the committed `TrackModel.rs` equals a fresh `Lower::Track`
//!   derivation.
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
		::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	let MountainRoot = LandRoot.join("Element/Mountain");

	let Text = M!((::MountainComposition::Model::Emit::Track_Model_Text::Fn(
			&MountainRoot,
		)) |> Context("track model derive"))?;

	let Committed = LandRoot
		.join("Element/Mountain/Configuration/Generated/Rest/TrackModel.rs");

	let Fresh = M!((Eliminate::Stage::Emit::Form::Fn(&Committed, &Text, "Mountain Build")) |> Context("track model form"))?;

	let Generator = Hosted::Provenance::Emit::Generator::New(
		"Maintain Build Mountain",
		"",
		"Maintain.Build.Mountain",
		"Maintain Build Mountain",
	);

	Hosted::Derivation::Drift::Declaration::Verify::Fn(
		&Hosted::Derivation::Drift::Declaration::Struct::New(&LandRoot, &Generator)
			.With_Label("track model artifact")
			.With_Outputs(vec![Hosted::Derivation::Artifact::New(
				Committed, Fresh,
			)]),
	)
	.Into_Result()
}
