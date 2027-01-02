//! # Gate::Check::Contract::RoundTrip::Activation_Round_Trip: Build a completed activation receipt and require it to pass its checks.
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
	let Activation = Operational::Activation::Activation::New::Fn(
		Operational::Activation::Cue::New::Fn(
			"gate.cell",
			Operational::Activation::Machine::ActivationMachine::Build,
		),
		Operational::Activation::Guard::New::Fn("allowed", true),
	);

	Operational::Activation::Activation::Check::Fn(&Activation)?;

	let Attempt = Operational::Activation::Invocation::New::Fn(Activation);

	Operational::Activation::Invocation::Check::Fn(&Attempt)?;

	let Receipt = Operational::Activation::Receipt::New::Fn(
		Attempt,
		Operational::Activation::Outcome::ActivationOutcomeEnum::Completed,
		"digest",
	);

	Operational::Activation::Receipt::Check::Fn(&Receipt)?;

	match Operational::Activation::Receipt::Passed::Fn(&Receipt) {
		true => Ok(()),

		false => Err(String::from("completed receipt did not pass")),
	}
}
