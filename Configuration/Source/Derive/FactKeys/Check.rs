//! # Derive::FactKeys::Check: freshness check for the generated key artifacts
//!
//! ## Contract
//!
//! - `At::Fn(Root) -> Result<(), String>`: re-derive both artifacts in memory
//!   and compare them with the committed `Keys.rs` and certificate; writes
//!   nothing. Refuses a stale artifact with its name.
//! - `Fn() -> Result<(), String>`: the same over the Land root resolved by
//!   `Runtime::Root::Fn::Fn`.
//!
//! ## Limits
//!
//! - Does not compare against a cached certificate; it re-derives from the
//!   protocol fact and `Route.rs` every time.
//! - Prints nothing: the result is the only output, so a JSON caller (`Maintain
//!   Validate --JSON`) stays machine-readable.

/// Check freshness of both generated artifacts under `Root`.
///
/// # Errors
///
/// Returns an error naming each stale artifact or an input that cannot be
/// derived.
pub fn Fn() -> Result<(), String> {

	let Root = crate::Runtime::Root::Fn::Fn().map_err(|Why| Why.to_string())?;

	At::Fn(&Root)
}

pub mod At {
	//! # Derive::FactKeys::Check::At: freshness check at an explicit root
	//!
	//! ## Contract
	//!
	//! - `Fn(Root) -> Result<(), String>`: compare a fresh derivation with the
	//!   committed artifacts under `Root`.

	/// Check freshness of both generated artifacts under `Root`.
	///
	/// # Errors
	///
	/// Returns an error naming each stale artifact or an input that cannot be
	/// derived.
	pub fn Fn(Root:&std::path::Path) -> Result<(), String> {
		let Artifacts = crate::Derive::FactKeys::Compute::Fn(Root)?;

		let mut Stale:Vec<&str> = Vec::new();

		for (Relative, Text) in [
			(
				crate::Derive::FactKeys::Constants::KeysRust,

				Artifacts.Keys.as_str(),
			),

			(
				crate::Derive::FactKeys::Constants::Certificate,

				Artifacts.Certificate.as_str(),
			),
		] {
			let Current = std::fs::read_to_string(Root.join(Relative)).ok();

			if Current.as_deref() != Some(Text) {
				Stale.push(Relative);
			}
		}

		if Stale.is_empty() {
			Ok(())
		} else {
			Err(format!(
				"stale: {} generated key artifact(s) differ: {}; run `Maintain FactKeys`",

				Stale.len(),

				Stale.join(", ")
			))
		}
	}
}
