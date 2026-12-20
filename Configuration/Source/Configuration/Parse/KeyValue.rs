//! # Configuration::Parse::KeyValue: parse one `KEY=VALUE` pair
//!
//! ## Contract
//!
//! - `Fn<K, V>(Text) -> Result<(K, V), String>`: splits `Text` at its first `=`
//!   and parses both halves into the caller's types.
//! - `MUST` split at the first `=` only, so the value may contain `=`
//!   (mechanism: `Text.find('=')` then `Text[At + 1..]`).
//! - Refuses a pair with no `=` and either half that fails to parse, with a
//!   distinct message for the key and for the value (mechanism: `Result` and
//!   `map_err`).
//!
//! ## Limits
//!
//! - Does not trim either half.
//! - Does not reject an empty key or an empty value beyond what `FromStr`
//!   rejects.

/// Parse one `KEY=VALUE` pair into the types the caller names.
///
/// # Errors
///
/// Returns `Err` when `Text` has no `=`, when the key fails `K::from_str`, or
/// when the value fails `V::from_str`.
pub(crate) fn Fn<K, V>(Text:&str) -> Result<(K, V), String>
where
	K: std::str::FromStr,

	V: std::str::FromStr,

	K::Err: std::fmt::Display,

	V::Err: std::fmt::Display, {

	let At = Text.find('=').ok_or_else(|| {
		format!("invalid KEY=value: no `=` found in `{Text}`")
	})?;

	Ok((
		Text[..At]
			.parse()
			.map_err(|Cause| format!("key parse error: {Cause}"))?,

		Text[At + 1..]
			.parse()
			.map_err(|Cause| format!("value parse error: {Cause}"))?,
	))
}
