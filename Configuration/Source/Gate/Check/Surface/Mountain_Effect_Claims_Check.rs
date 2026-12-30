//! # Gate::Check::Surface::Mountain_Effect_Claims_Check: The committed `Configuration/Generated/Rest/EffectClaims.rs` equals a fresh
//!
//! ## Contract
//!
//! - `Fn`: The committed `Configuration/Generated/Rest/EffectClaims.rs` equals
//!   a fresh
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Surface`; the parent module owns the shared
//!   contract.

/// The committed `Configuration/Generated/Rest/EffectClaims.rs` equals a fresh
/// reflection of the effect claim domains: run
/// `Rest::Fact::Upstream::EffectClaims::Fn::Fn`
/// over the `CreateEffectForRequest` domains and `Channel.rs`, publish the
/// typed rows into a freshly created temp knowledge store, render them through
/// `Build::Transaction::Mountain::Fact::EffectClaims::Fn::Fn`, run the shared
/// `Eliminate::Stage::Emit::Form::Fn` form stage and byte-compare the result
/// with the committed file. An absent or underivable fact fails the check
/// instead of falling back to the committed generated module.
pub fn Fn() -> Result<(), String> {
	static Sequence:std::sync::atomic::AtomicU64 =
		std::sync::atomic::AtomicU64::new(0);

	let LandRoot =
		::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	let ID = Sequence.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

	let Temp = LandRoot
		.join("Target")
		.join(format!("MountainEffectClaimsCheck-{}-{ID}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Temp);

	let Outcome = (|| -> Result<(), String> {
		std::fs::create_dir_all(&Temp).map_err(|Cause| {
			format!("effect claims gate temporary directory: {Cause}")
		})?;

		let Store = Temp.join("Knowledge.redb");

		let Channel = LandRoot
			.join(::Derive::Implementation::Path::Common::Channel::Const);

		Rest::Fact::Upstream::EffectClaims::Contract::Write::Fn(
			&Store,
			&M!((Rest::Fact::Upstream::EffectClaims::Fn::Fn(
				&LandRoot.join(
					"Element/Mountain/Configuration/Source/Track/Effect/\
			 CreateEffectForRequest",
				),

				&Channel,
			)) |> Context("effect claims fact"))?,
		)
		.map_err(|Each| format!("effect claims fact write: {Each}"))?;

		let Fact = Store;

		let Text = M!((crate::Build::Transaction::Mountain::Fact::EffectClaims::Fn::Fn(
				&Fact,
			)) |> Context("effect claims render"))?;

		let Committed = LandRoot.join(
			"Element/Mountain/Configuration/Generated/Rest/EffectClaims.rs",
		);

		let Fresh = M!((Eliminate::Stage::Emit::Form::Fn(
			&Committed,

			&Text,

			"Mountain Build",
		)) |> Context("effect claims form"))?;

		let Generator = Hosted::Provenance::Emit::Generator::New(
			"Maintain Build Mountain",
			"",
			"Maintain.Build.Mountain",
			"Maintain Build Mountain",
		);

		Hosted::Derivation::Drift::Verify(
			&Hosted::Derivation::Drift::Declaration::New(&LandRoot, &Generator)
				.With_Label("effect-claims artifact")
				.With_Outputs(vec![Hosted::Derivation::Artifact::New(
					Committed, Fresh,
				)]),
		)
		.Into_Result()
	})();

	let _ = std::fs::remove_dir_all(&Temp);

	Outcome
}
