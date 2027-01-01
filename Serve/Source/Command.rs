//! # Serve::Command: the `Maintain Serve` verb
//!
//! ## Contract
//!
//! - `Fn(Root, Host, Port, Arguments) -> Type<()>`: parses `Arguments` with
//!   `ParseArgument::Fn`, applies explicit `Host`/`Port` overrides, resolves
//!   `Root` (current directory when omitted) and runs `Server::Fn`.
//! - Refuses `Port == 0` and an unresolvable listener with `Enum::Command`.
//!
//! ## Limits
//!
//! - Does not daemonize or manage a lease: the process lives until the listener
//!   fails or the launcher's process tree is killed.

use std::path::PathBuf;

use super::{ParseArgument, Resolve, Server};

/// Serve one Rest tree as a read-only static HTTP host.
pub fn Fn(
	Root: Option<PathBuf>,

	Host: Option<String>,

	Port: Option<u16>,

	Arguments: Vec<String>,
) -> ErrorResultType<()> {

	let Parsed = ParseArgument::Fn(&Arguments);

	let Host = Host.unwrap_or(Parsed.Host);

	let Port = Port.unwrap_or(Parsed.Port);

	if Port == 0 {
		return Err(RuntimeErrorEnum::Refused(String::from(
			"Serve --Port must be 1..65535",
		)));
	}

	let Root = match Root {
		Some(Root) => Root,

		None => {
			std::env::current_dir().map_err(|Cause| {
				RuntimeErrorEnum::Command(format!("current directory: {Cause}"))
			})?
		},
	};

	let Root = Resolve::Make_Absolute(&Root);

	Server::Fn(&Root, &Host, Port).map_err(|Cause| {
		RuntimeErrorEnum::Command(format!(
			"Serve {Host}:{Port} from {}: {Cause}",

			Root.display()
		))
	})?;

	Ok(())
}

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
