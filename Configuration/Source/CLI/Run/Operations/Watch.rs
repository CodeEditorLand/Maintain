//! # CLI::Run::Operations::Watch: Run the Rest live provider for Tauri dev.
//!
//! ## Contract
//!
//! - `Fn(Port, Variant) -> Type<()>`: the `Watch` verb: Run the Rest live
//!   provider for Tauri dev.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Run the Rest live provider for Tauri dev.
pub fn Fn(Port: Option<u16>, Variant: Option<String>) -> ErrorResultType<()> {
	::Watch::Run::Fn(Port, Variant)
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
