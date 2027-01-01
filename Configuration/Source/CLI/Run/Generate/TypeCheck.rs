//! # CLI::Run::Generate::TypeCheck: Type-check a TypeScript file or project with the tsrs compiler.
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Fast>, <SkipLibCheck>) -> Type<()>`: the `TypeCheck` verb:
//!   Type-check a TypeScript file or project with the tsrs compiler.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Type-check a TypeScript file or project with the tsrs compiler.
pub fn Fn(Path:std::path::PathBuf, Fast:bool, SkipLibCheck:bool) -> ErrorResultType<()> {

	let Checked = ::Generator::TypeCheck::Fn(&Path, Fast, SkipLibCheck)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	for Each in &Checked.Body.Diagnostics {
		println!(
			"{}({},{}): {} {}: {}",

			Each.Body.Path,

			Each.Body.Line,

			Each.Body.Column,

			Each.Body.Severity,

			Each.Body.Code,

			Each.Body.Message
		);
	}

	println!(
		"TypeCheck: {} error(s), {} warning(s) [tsrs]",

		Checked.Body.Errors, Checked.Body.Warnings
	);

	match Checked.Body.Errors {
		0 => Ok(()),

		_ => {
			Err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused(format!(
				"{} type error(s)",

				Checked.Body.Errors
			)))
		},
	}
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
