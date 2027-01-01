//! # CLI::Run::Operations::Serve: Serve a browser-shell Rest tree as a read-only static HTTP host.
//!
//! ## Contract
//!
//! - `Fn(Root, Host, Port, Arguments) -> Type<()>`: the `Serve` verb. `Root`
//!   defaults to the current directory; `Host`/`Port` override the values
//!   parsed from `Arguments` (`--host`/`-H`/`--host=`,
//!   `--port`/`-p`/`--port=`).
//! - The static host owner is `::Serve`; this handler only forwards the parsed
//!   verb arguments.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Serve a browser-shell Rest tree as a read-only static HTTP host.
pub fn Fn(
	Root: Option<std::path::PathBuf>,

	Host: Option<String>,

	Port: Option<u16>,

	Arguments: Vec<String>,
) -> ErrorResultType<()> {
	::Serve::Command::Fn(Root, Host, Port, Arguments)
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
