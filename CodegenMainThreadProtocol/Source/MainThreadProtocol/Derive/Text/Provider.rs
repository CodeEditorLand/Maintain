//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Text::Provider: flatten one provider-id owner to canonical text
//!
//! ## Contract
//!
//! - `Fn(Provider:Option<&Value>) -> String`: format `Namespace|MintedBy|Key`,
//!   or the empty string when the owner is absent or null.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Derive::Text`;
//!   the parent module owns the shared contract.

/// Flatten one provider-id owner to its canonical text.
pub fn Fn(Provider: Option<&Value>) -> String {
	match Provider {
		Some(Provider) if !Provider.is_null() => {
			format!(
				"{}|{}|{}",
				Str(Provider, "Namespace"),
				Str(Provider, "MintedBy"),
				Str(Provider, "Key"),
			)
		},

		_ => String::new(),
	}
}

use serde_json::Value;

use crate::MainThreadProtocol::Derive::Field::Str::Fn as Str;
