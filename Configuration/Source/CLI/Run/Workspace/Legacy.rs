//! # CLI::Run::Workspace::Legacy: Run the environment-driven legacy build path.
//!
//! ## Contract
//!
//! - `Fn(<Command>) -> Type<()>`: the `Legacy` verb: Run the environment-driven
//!   legacy build path.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Run the environment-driven legacy build path.
pub fn Fn(Command: Vec<String>) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	let (Program, Args) = match Command.split_first() {
		Some((Program, Args)) => (Program, Args),

		None => {
			return Err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
					"legacy: name a command after `--`".to_string(),
				),
			);
		},
	};

	let Borrowed: Vec<&str> = Args.iter().map(|Each| Each.as_str()).collect();

	let Done = ::Runtime::Command::Run::Fn(Program, &Borrowed, &LandRoot)?;

	print!("{}{}", Done.Stdout, Done.Stderr);

	match Done.Code {
		0 => Ok(()),

		Code => {
			Err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
				format!("legacy: {} exited {}", Program, Code),
			))
		},
	}
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
