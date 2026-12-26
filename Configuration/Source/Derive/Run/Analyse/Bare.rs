//! # Derive::Run::Analyse::Bare: The bare type name inside any container spelling.
//!
//! ## Contract
//!
//! - `Fn`: The bare type name inside any container spelling.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Run::Analyse`; the parent module owns the shared
//!   contract.

/// The bare type name inside any container spelling.
///
/// `Vec<Position>` needs `Position` carried exactly as a bare `Position` does.
pub(crate) fn Fn(Written:&str) -> String {

	let mut Each = Written.trim();

	loop {
		let Inner = Each
			.strip_prefix("Vec<")
			.or_else(|| Each.strip_prefix("Option<"))
			.and_then(|Each| Each.strip_suffix('>'));

		match Inner {
			Some(Inner) => Each = Inner,

			None => break,
		}
	}

	Each.to_string()
}
