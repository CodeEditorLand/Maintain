//! # Gate::Check::Contract::Activation_Round_Trip: Build a completed activation receipt and require it to pass its checks.
//!
//! ## Contract
//!
//! - `Fn`: Build a completed activation receipt and require it to pass its
//!   checks.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Contract`; the parent module owns the shared
//!   contract.

/// Build a completed activation receipt and require it to pass its checks.
pub fn Fn() -> Result<(), String> {
	let Activation = Operational::Activation::Activation::ActivationActivation::New(
		Operational::Activation::Cue::ActivationCue::New(
			"gate.cell",
			Operational::Activation::Machine::ActivationMachine::Build,
		),
		Operational::Activation::Guard::ActivationGuard::New("allowed", true),
	);

	Activation.Check()?;

	let Attempt = Operational::Activation::Invocation::ActivationInvocation::New(Activation);

	Attempt.Check()?;

	let Receipt = Operational::Activation::Receipt::ActivationReceipt::New(
		Attempt,
		Operational::Activation::Outcome::ActivationOutcomeEnum::Completed,
		"digest",
	);

	Receipt.Check()?;

	match Receipt.Passed() {
		true => Ok(()),

		false => Err(String::from("completed receipt did not pass")),
	}
}
