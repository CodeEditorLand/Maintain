//! # DeriveReverse::Reverse::Validate::Split_Alias: Split an `ExtHost*$*` legacy alias key into its prefix and `$` method.
//!
//! ## Contract
//!
//! - `Fn`: Split an `ExtHost*$*` legacy alias key into its prefix and `$`
//!   method.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Validate`; the parent module owns the shared
//!   contract.

/// Split an `ExtHost*$*` legacy alias key into its prefix and `$` method.
pub fn Fn(Key:&str) -> Option<(String, String)> {

	let Index = Key.find('$')?;

	if Index == 0 {
		return None;
	}

	let Prefix = &Key[..Index];

	if !Prefix.starts_with("ExtHost") {
		return None;
	}

	Some((Prefix.to_string(), Key[Index..].to_string()))
}
