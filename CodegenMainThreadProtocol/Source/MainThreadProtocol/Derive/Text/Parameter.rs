//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Text::Parameter: format one parameter-shape entry
//!
//! ## Contract
//!
//! - `Fn`: `Fn(Name:&str, Type:&str, Optional:bool, Rest:bool) -> String`: format `...name:type?` with the rest prefix and optional suffix applied.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Derive::Text`; the parent module owns the shared contract.

/// Format one parameter-shape entry.
pub fn Fn(
	Name: &str,

	Type: &str,

	Optional: bool,

	Rest: bool,
) -> String {
	let mut Text = String::new();

	if Rest {
		Text.push_str("...");
	}

	Text.push_str(Name);

	Text.push(':');

	Text.push_str(Type);

	if Optional {
		Text.push('?');
	}

	Text
}

