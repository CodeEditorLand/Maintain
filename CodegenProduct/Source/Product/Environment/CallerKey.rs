//! # CodegenProduct::Product::Environment::CallerKey: whether the caller variable wins
//!
//! ## Contract
//!
//! - `Fn(Key:&str) -> bool`: whether the caller's own exported variable wins
//!   over the files.
//! - `MUST` let a caller variable win only for `Tier*`, `Product*`, `Network*`
//!   and the keys in `Common::Environment::Keys::Caller` (mechanism:
//!   `CallerKey` passed to `Resolve_Map`).
//!
//! ## Limits
//!
//! - Does not own the caller-key vocabulary; `Common::Environment::Keys` owns
//!   it.

/// Whether the caller's own exported variable wins over the files.
pub fn Fn(Key:&str) -> bool {

	Key.starts_with("Tier")

		|| Key.starts_with("Product")

		|| Key.starts_with("Network")

		|| Common::Environment::Keys::Caller::Const.contains(&Key)
}
