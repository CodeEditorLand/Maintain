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
pub fn Fn(At:Option<String>) -> Type<()> {
	let At = At.ok_or_else(|| {
		::Generator::Runtime::Error::Enum::Refused(String::from(
			"Parse needs --At <file>",
		))
	})?;

	let Summary =
		Syntactic::Fn::Fn(std::path::Path::new(&At)).map_err(|Each| {
			::Generator::Runtime::Error::Enum::Knowledge(format!("{Each}"))
		})?;

	println!(
		"{} \\ {} byte(s) \\ {} item(s) \\ {} import(s)",
		Summary.Language,
		Summary.Bytes,
		Summary.Items.len(),
		Summary.Imports.len()
	);

	for Each in &Summary.Items {
		println!("  {:<10} {}", Each.Kind, Each.Name);
	}

	for Each in &Summary.Imports {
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
						Checked.Errors, Checked.Warnings
					);

					for Each in &Checked.Diagnostics {
						println!(
							"  {}({},{}): {} {}: {}",
							Each.Path,
							Each.Line,
							Each.Column,
							Each.Severity,
							Each.Code,
							Each.Message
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

use ::Generator::Runtime::Error::Result::Type;
