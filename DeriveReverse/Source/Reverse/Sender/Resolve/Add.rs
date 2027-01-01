//! # DeriveReverse::Reverse::Sender::Resolve::Add: Record one resolved key with its file and optional sender kind.
//!
//! ## Contract
//!
//! - `Fn`: Record one resolved key with its file and optional sender kind.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Sender::Resolve`; the parent module
//!   owns the shared contract.

/// Record one resolved key with its file and optional sender kind.
pub fn Fn(Out: &mut Found, Method: &str, File: &str, Kind: Option<&str>) {
	if Method.is_empty() {
		return;
	}

	let Entry = Out.Keys.entry(Method.to_string()).or_default();

	if !Entry.iter().any(|Each| Each == File) {
		Entry.push(File.to_string());
	}

	if let Some(Kind) = Kind {
		Out.Kinds
			.entry(Method.to_string())
			.or_default()
			.insert(Kind.to_string());
	}
}

use crate::Reverse::Sender::Found::SenderFound as Found;
