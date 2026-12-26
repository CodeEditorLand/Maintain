//! # Derive::Relay::Check::Fallback: Mirror `RelayMethod`'s fallback for one surface and method.
//!
//! ## Contract
//!
//! - `Fn`: Mirror `RelayMethod`'s fallback for one surface and method.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Check`; the parent module owns the shared
//!   contract.

/// Mirror `RelayMethod`'s fallback for one surface and method.
pub fn Fn(Table:&Table::Struct, Surface:&str, Method:&str) -> String {

	let Shape = match Surface.strip_prefix("ExtHostRPC/") {
		Some(Rest) => Rest,

		None => Surface,
	};

	let Key = format!("{Shape}/{Method}");

	if let Some(Each) = Table.Entry.iter().find(|Each| Each.Key == Key) {
		return Each.Wire.clone();
	}

	if Table.ScmSurfaces.contains(Shape) && Method.starts_with('$') {
		return format!("$scm:{}", &Method[1..]);
	}

	let Stripped = Method.strip_prefix('$').unwrap_or(Method);

	if Table.Ambiguous.contains(Stripped) {
		return format!("{Shape}.{Stripped}");
	}

	Stripped.to_string()
}

use crate::Derive::Relay::Record::Table;
