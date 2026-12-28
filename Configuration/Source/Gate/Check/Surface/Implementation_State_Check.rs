//! # Gate::Check::Surface::Implementation_State_Check: The committed implementation-state ledger equals a fresh derivation.
//!
//! ## Contract
//!
//! - `Fn`: The committed `Element/Maintain/Model/ImplementationState.json`
//!   equals a fresh `Derive::Implementation::Derive::Render` derivation with an
//!   empty in-flight scope; a difference names `Maintain Implementation`.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Surface`; the parent module owns the shared
//!   contract.

/// The committed implementation-state ledger equals a fresh derivation.
pub fn Fn() -> Result<(), String> {
	let LandRoot =
		crate::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	let Rendered =
		crate::Derive::Implementation::Derive::Render::Fn(&LandRoot, &[])?;

	let At = LandRoot
		.join(crate::Derive::Implementation::Path::Maintain::LedgerPath::Const);

	let Generator = Hosted::Provenance::Emit::Generator::New(
		"Maintain Implementation",
		"",
		"Maintain.Implementation",
		"Maintain Implementation",
	);

	Hosted::Derivation::Drift::Verify(
		&Hosted::Derivation::Drift::Declaration::New(&LandRoot, &Generator)
			.With_Label("implementation-state artifact")
			.With_Outputs(vec![Hosted::Derivation::Artifact::New(
				At, Rendered,
			)]),
	)
	.Into_Result()
}
