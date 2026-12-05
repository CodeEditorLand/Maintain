//! # Configuration::Parse::KeyValue: parse one `KEY=VALUE` pair
//!
//! ## What this is
//!
//! Splits a command-line argument at its first `=` and parses both halves
//! into the types the caller asks for.
//!
//! ## Why it exists
//!
//! The build and the run both accept repeated `--Env KEY=VALUE` overrides.
//! One parser means the split rule and the two error messages are shared, so
//! a malformed override is reported the same way everywhere.
//!
//! ## What it refuses
//!
//! - A missing `=`: the pair is refused, not guessed.
//! - A second `=` as a separator: the value may itself contain one.
//! - A silent parse failure: the key and the value report separately.

/// Parse one `KEY=VALUE` pair into the types the caller names.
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
