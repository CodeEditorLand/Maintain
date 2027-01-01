//! # CLI::Run::Planning::Receipt: Record what a tree actually contains, as a receipt.
//!
//! ## Contract
//!
//! - `Fn(<Subject>, <Variant>, <Tree>, <Facts>, <Out>, <Show>) -> Type<()>`:
//!   the `Receipt` verb: Record what a tree actually contains, as a receipt.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Record what a tree actually contains, as a receipt.
pub fn Fn(
	Subject: String,

	Variant: String,

	Tree: Option<String>,

	Facts: Option<String>,

	Out: Option<String>,

	Show: bool,
) -> ErrorResultType<()> {
	let Out = Out.ok_or_else(|| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(String::from(
			"Receipt needs --Out <receipt.json>",
		))
	})?;

	if Show {
		let Receipt = ::Receipt::Show::Fn(std::path::Path::new(&Out)).map_err(
			|Each| {
				::Generator::Runtime::Error::RuntimeErrorEnum::Knowledge(
					format!("{Each}"),
				)
			},
		)?;

		println!(
			"receipt {} subject={} variant={} observed={} verdict={}",
			Receipt.Schema,
			Receipt.Subject,
			Receipt.Variant,
			Receipt.Observed.len(),
			Receipt.Verdict
		);

		return Ok(());
	}

	let Tree = Tree.ok_or_else(|| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(String::from(
			"Receipt needs --Tree <path>",
		))
	})?;

	let Receipt = match &Facts {
		Some(Facts) => {
			::Receipt::Observe::Fn(
				std::path::Path::new(&Out),
				&Subject,
				&Variant,
				std::path::Path::new(&Tree),
				std::path::Path::new(Facts),
			)
		},

		None => {
			::Receipt::Write::Fn(
				std::path::Path::new(&Out),
				&Subject,
				&Variant,
				std::path::Path::new(&Tree),
				"observed",
			)
		},
	}
	.map_err(|Each| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Knowledge(format!(
			"{Each}"
		))
	})?;

	println!(
		"receipt written: {} ({} row(s), subject {}, verdict {})",
		Out,
		Receipt.Observed.len(),
		Receipt.Subject,
		Receipt.Verdict
	);

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
