//! # CLI::Run::Planning::Reconcile: Compare a plan with a receipt; the difference is the next requirement.
//!
//! ## Contract
//!
//! - `Fn(<Plan>, <Receipt>) -> Type<()>`: the `Reconcile` verb: Compare a plan
//!   with a receipt; the difference is the next requirement.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Compare a plan with a receipt; the difference is the next requirement.
pub fn Fn(
	Plan: Option<String>,

	Receipt: Option<String>,
) -> ErrorResultType<()> {
	let Plan = Plan.ok_or_else(|| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(String::from(
			"Reconcile needs --Plan <plan.json>",
		))
	})?;

	let Receipt = Receipt.ok_or_else(|| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(String::from(
			"Reconcile needs --Receipt <receipt.json>",
		))
	})?;

	let Delta = ::Reconcile::Fn::Fn(
		std::path::Path::new(&Plan),
		std::path::Path::new(&Receipt),
	)
	.map_err(|Each| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Knowledge(format!(
			"{Each}"
		))
	})?;

	if Delta.Empty() {
		println!("reconciled: the receipt satisfies the plan");

		return Ok(());
	}

	println!(
		"missing {} \\ extra {} \\ changed {}",
		Delta.Missing.len(),
		Delta.Extra.len(),
		Delta.Changed.len()
	);

	for Each in &Delta.Missing {
		println!("  missing  {Each}");
	}

	for Each in &Delta.Extra {
		println!("  extra    {Each}");
	}

	for Each in &Delta.Changed {
		println!("  changed  {Each}");
	}

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
