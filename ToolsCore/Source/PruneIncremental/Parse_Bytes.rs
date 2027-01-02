//! # ToolsCore::PruneIncremental::Parse_Bytes: one public prune leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Parse_Bytes` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Parse a `--Budget` value: bytes (`1048576`) or a binary suffix
/// (`KiB`, `MiB`, `GiB`, `TiB`, `K`, `M`, `G`, `T`, `KB`, `MB`, `GB`, `TB`,
/// `B`; case-insensitive, decimals allowed with a suffix).
///
/// # Errors
///
/// Returns a message for an empty, negative, non-numeric or overflowing value.
pub fn Fn(Text: &str) -> Result<u64, String> {
	let Trimmed = Text.trim();

	if Trimmed.is_empty() {
		return Err("budget must not be empty".to_string());
	}

	let Lower = Trimmed.to_ascii_lowercase();

	let (Number, Multiplier) = if let Some(Value) = Lower.strip_suffix("tib") {
		(Value, 1024u64.pow(4))
	} else if let Some(Value) = Lower.strip_suffix("gib") {
		(Value, 1024u64.pow(3))
	} else if let Some(Value) = Lower.strip_suffix("mib") {
		(Value, 1024u64.pow(2))
	} else if let Some(Value) = Lower.strip_suffix("kib") {
		(Value, 1024u64)
	} else if let Some(Value) = Lower.strip_suffix("tb") {
		(Value, 1024u64.pow(4))
	} else if let Some(Value) = Lower.strip_suffix("gb") {
		(Value, 1024u64.pow(3))
	} else if let Some(Value) = Lower.strip_suffix("mb") {
		(Value, 1024u64.pow(2))
	} else if let Some(Value) = Lower.strip_suffix("kb") {
		(Value, 1024u64)
	} else if let Some(Value) = Lower.strip_suffix('t') {
		(Value, 1024u64.pow(4))
	} else if let Some(Value) = Lower.strip_suffix('g') {
		(Value, 1024u64.pow(3))
	} else if let Some(Value) = Lower.strip_suffix('m') {
		(Value, 1024u64.pow(2))
	} else if let Some(Value) = Lower.strip_suffix('k') {
		(Value, 1024u64)
	} else if let Some(Value) = Lower.strip_suffix('b') {
		(Value, 1)
	} else {
		(Lower.as_str(), 1)
	};

	let Number = Number.trim();

	if Number.is_empty() {
		return Err(format!(
			"invalid budget '{Text}': missing number before suffix"
		));
	}

	if let Ok(Exact) = Number.parse::<u64>() {
		return Exact.checked_mul(Multiplier).ok_or_else(|| {
			format!("invalid budget '{Text}': value overflows u64 bytes")
		});
	}

	let Value: f64 = Number.parse().map_err(|_| {
		format!(
			"invalid budget '{Text}': use bytes or a suffix such as MiB/GiB"
		)
	})?;

	if !Value.is_finite() || Value < 0.0 {
		return Err(format!(
			"invalid budget '{Text}': value must be finite and non-negative"
		));
	}

	let Bytes = Value * (Multiplier as f64);

	if !Bytes.is_finite() || Bytes > (u64::MAX as f64) {
		return Err(format!(
			"invalid budget '{Text}': value overflows u64 bytes"
		));
	}

	Ok(Bytes.round() as u64)
}


use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
