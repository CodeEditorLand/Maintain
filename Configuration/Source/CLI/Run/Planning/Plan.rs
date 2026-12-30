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
	Variant:String,

	Facts:Option<String>,

	Out:Option<String>,

	Check:bool,
) -> Type<()> {
	let Out = Out.ok_or_else(|| {
		::Generator::Runtime::Error::Enum::Refused(String::from(
			"Plan needs --Out <plan.json>",
		))
	})?;

	if Check {
		let Plan = crate::Plan::Check::Fn(std::path::Path::new(&Out)).map_err(
			|Each| {
				::Generator::Runtime::Error::Enum::Knowledge(format!("{Each}"))
			},
		)?;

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
		::Generator::Runtime::Error::Enum::Refused(String::from(
			"Plan needs --Facts <services.json>",
		))
	})?;

	let Queue = crate::Resolve::Fn::Fn(std::path::Path::new(&Facts)).map_err(
		|Each| ::Generator::Runtime::Error::Enum::Knowledge(format!("{Each}")),
	)?;

	let Bytes =
		std::fs::read(&Facts).map_err(::Generator::Runtime::Error::Enum::IO)?;

	let Inputs = vec![crate::Plan::Input::Struct {
		ID:Facts.clone(),

		Digest:Identity::Digest::Type::Fn(&Bytes).Text().to_string(),
	}];

	let Selection = Queue
		.iter()
		.map(|Each| {
			crate::Plan::Selection::Struct {
				Digest:String::new(),

				// Nothing is expected of a subject until it is observed
				// once.
				ID:Each.ID.clone(),
			}
		})
		.collect();

	let Plan = crate::Plan::Write::Fn(
		std::path::Path::new(&Out),
		&Variant,
		Inputs,
		Selection,
	)
	.map_err(|Each| {
		::Generator::Runtime::Error::Enum::Knowledge(format!("{Each}"))
	})?;

	println!(
		"plan written: {} (variant {}, {} selected)",
		Out,
		Plan.Variant,
		Plan.Selection.len()
	);

	Ok(())
}

use ::Generator::Runtime::Error::Result::Type;
