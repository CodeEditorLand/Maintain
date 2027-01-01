//! # CLI::Run::Planning::Plan: Freeze a resolution into an immutable plan for one variant.
//!
//! ## Contract
//!
//! - `Fn(<Variant>, <Facts>, <Out>, <Check>) -> Type<()>`: the `Plan` verb:
//!   Freeze a resolution into an immutable plan for one variant.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Freeze a resolution into an immutable plan for one variant.
pub fn Fn(
	Variant: String,

	Facts: Option<String>,

	Out: Option<String>,

	Check: bool,
) -> ErrorResultType<()> {
	let Out = Out.ok_or_else(|| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(String::from(
			"Plan needs --Out <plan.json>",
		))
	})?;

	if Check {
		let Plan =
			::Plan::Check::Fn(std::path::Path::new(&Out)).map_err(|Each| {
				::Generator::Runtime::Error::RuntimeErrorEnum::Knowledge(
					format!("{Each}"),
				)
			})?;

		println!(
			"plan {} variant={} inputs={} selection={}",
			Plan.Schema,
			Plan.Variant,
			Plan.Inputs.len(),
			Plan.Selection.len()
		);

		return Ok(());
	}

	let Facts = Facts.ok_or_else(|| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(String::from(
			"Plan needs --Facts <services.json>",
		))
	})?;

	let Queue =
		::Resolve::Fn::Fn(std::path::Path::new(&Facts)).map_err(|Each| {
			::Generator::Runtime::Error::RuntimeErrorEnum::Knowledge(format!(
				"{Each}"
			))
		})?;

	let (Digest_Text, _) =
		Hosted::Digest::Stream::Read(std::path::Path::new(&Facts))
			.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::IO)?;

	let Inputs = vec![::Plan::Input::PlanInputRow {
		ID: Facts.clone(),

		Digest: Digest_Text,
	}];

	let Selection = Queue
		.iter()
		.map(|Each| {
			::Plan::Selection::PlanSelection {
				Digest: String::new(),

				// Nothing is expected of a subject until it is observed
				// once.
				ID: Each.ID.clone(),
			}
		})
		.collect();

	let Plan = ::Plan::Write::Fn(
		std::path::Path::new(&Out),
		&Variant,
		Inputs,
		Selection,
	)
	.map_err(|Each| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Knowledge(format!(
			"{Each}"
		))
	})?;

	println!(
		"plan written: {} (variant {}, {} selected)",
		Out,
		Plan.Variant,
		Plan.Selection.len()
	);

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
