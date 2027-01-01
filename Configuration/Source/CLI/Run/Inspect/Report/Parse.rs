//! # CLI::Run::Inspect::Report::Parse: Summarise one source file: its declarations and imports.
//!
//! ## Contract
//!
//! - `Fn(<At>) -> Type<()>`: the `Parse` verb: Summarise one source file: its
//!   declarations and imports.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Summarise one source file: its declarations and imports.
pub fn Fn(At:Option<String>) -> ErrorResultType<()> {

	let At = At.ok_or_else(|| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(String::from(
			"Parse needs --At <file>",
		))
	})?;

	let Summary =
		Syntactic::Fn::Fn(std::path::Path::new(&At)).map_err(|Each| {
			::Generator::Runtime::Error::RuntimeErrorEnum::Knowledge(format!("{Each}"))
		})?;

	println!(
		"{} \\ {} byte(s) \\ {} item(s) \\ {} import(s)",

		Summary.Body.Language,

		Summary.Body.Bytes,

		Summary.Body.Items.len(),

		Summary.Body.Imports.len()
	);

	for Each in &Summary.Body.Items {
		println!("  {:<10} {}", Each.Body.Kind, Each.Body.Name);
	}

	for Each in &Summary.Body.Imports {
		println!("  import     {Each}");
	}

	match ::Generator::TypeCheck::Is_Script(std::path::Path::new(&At)) {
		true => {
			match ::Generator::TypeCheck::Fn(
				std::path::Path::new(&At),

				false,

				true,
			) {
				Ok(Checked) => {
					println!(
						"  type check: {} error(s), {} warning(s) \
						 [tsrs]",
						Checked.Body.Errors, Checked.Body.Warnings
					);

					for Each in &Checked.Body.Diagnostics {
						println!(
							"  {}({},{}): {} {}: {}",

							Each.Body.Path,

							Each.Body.Line,

							Each.Body.Column,

							Each.Body.Severity,

							Each.Body.Code,

							Each.Body.Message
						);
					}
				},

				Err(Cause) => {
					println!("  type check skipped: {Cause}");
				},
			}
		},

		false => {},
	}

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
