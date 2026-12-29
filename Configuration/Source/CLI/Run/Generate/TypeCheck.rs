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
pub fn Fn(Path:std::path::PathBuf, Fast:bool, SkipLibCheck:bool) -> Type<()> {
	let Checked = ::Generator::TypeCheck::Fn(&Path, Fast, SkipLibCheck)
		.map_err(::Generator::Runtime::Error::Enum::Refused)?;

	for Each in &Checked.Diagnostics {
		println!(
			"{}({},{}): {} {}: {}",
			Each.Path,
			Each.Line,
			Each.Column,
			Each.Severity,
			Each.Code,
			Each.Message
		);
	}

	println!(
		"TypeCheck: {} error(s), {} warning(s) [tsrs]",
		Checked.Errors, Checked.Warnings
	);

	match Checked.Errors {
		0 => Ok(()),

		_ => {
			Err(::Generator::Runtime::Error::Enum::Refused(format!(
				"{} type error(s)",
				Checked.Errors
			)))
		},
	}
}

use ::Generator::Runtime::Error::Result::Type;
