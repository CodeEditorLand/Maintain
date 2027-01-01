//! # DeriveRun::Run::Entry::Split: Split one `path:Type` dependency argument.
//!
//! ## Contract
//!
//! - `Fn`: Split one `path:Type` dependency argument.
//!
//! ## Limits
//!
//! - One leaf of `DeriveRun::Run::Entry`; the parent module owns the shared
//!   contract.

/// Split one `path:Type` dependency argument.
pub fn Fn(
	Written: &str,
) -> ::Generator::Runtime::Error::Result::ErrorResultType<(String, String)> {
	match Written.rsplit_once(':') {
		Some((Path, Type)) if !Path.is_empty() && !Type.is_empty() => {
			Ok((Path.to_string(), Type.to_string()))
		},

		_ => {
			Err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
				format!("Derive: `--Dependency {Written}` is not `path:Type`"),
			))
		},
	}
}

use std::path::Path;
