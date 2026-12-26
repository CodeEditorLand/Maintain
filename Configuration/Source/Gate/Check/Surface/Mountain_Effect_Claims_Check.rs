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
/// over the `CreateEffectForRequest` domains and `Channel.rs`, write the fact
/// into a temp dir, render it through
/// `Build::Transaction::Mountain::Fact::EffectClaims::Fn::Fn`, run the shared
/// `Eliminate::Stage::Emit::Form::Fn` form stage and byte-compare the result
/// with the committed file. An absent or underivable fact fails the check
/// instead of falling back to the committed generated module.
pub fn Fn() -> Result<(), String> {

	static Sequence:std::sync::atomic::AtomicU64 =
		std::sync::atomic::AtomicU64::new(0);

	let LandRoot =
		crate::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	let ID = Sequence.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

	let Temp = LandRoot
		.join("Target")
		.join(format!("MountainEffectClaimsCheck-{}-{ID}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Temp);

	let Outcome = (|| -> Result<(), String> {
		let FactDir = Temp.join("Fact");

		std::fs::create_dir_all(&FactDir)
			.map_err(|Cause| format!("effect claims gate temp dir: {Cause}"))?;

		let Channel = LandRoot
			.join(crate::Derive::Implementation::Path::Common::Channel::Const);

		Rest::Fact::Upstream::EffectClaims::Contract::Write::Fn(
			&FactDir,

			&Rest::Fact::Upstream::EffectClaims::Fn::Fn(
				&LandRoot.join(
					"Element/Mountain/Configuration/Source/Track/Effect/\
			 CreateEffectForRequest",
				),

				&Channel,
			)
			.map_err(|Each| format!("effect claims fact: {Each}"))?,
		)
		.map_err(|Each| format!("effect claims fact write: {Each}"))?;

		let Fact = FactDir.join("effectClaims.json");

		let Text =
			crate::Build::Transaction::Mountain::Fact::EffectClaims::Fn::Fn(
				&Fact,
			)
			.map_err(|Each| format!("effect claims render: {Each}"))?;

		let Committed = LandRoot.join(
			"Element/Mountain/Configuration/Generated/Rest/EffectClaims.rs",
		);

		let Fresh = Eliminate::Stage::Emit::Form::Fn(
			&Committed,

			&Text,

			"Mountain Build",
		)
		.map_err(|Each| format!("effect claims form: {Each}"))?;

		let Actual = std::fs::read(&Committed).map_err(|Each| {
			format!("effect claims committed {}: {Each}", Committed.display())
		})?;

		match Actual.as_slice() == Fresh.as_bytes() {
			true => Ok(()),

			false => {
				Err(format!(
					"Mountain Configuration/Generated/Rest/EffectClaims.rs differs \
				 from the fresh effectClaims reflection ({} committed bytes, {} \
				 fresh bytes); run `Maintain Build Mountain`",
					Actual.len(),

					Fresh.len()
				))
			},
		}
	})();

	let _ = std::fs::remove_dir_all(&Temp);

	Outcome
}
