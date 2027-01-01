//! # DeriveSkyChannel::SkyChannel::Extract::Helper::Common_Suffix: The number of trailing path segments two module paths share.
//!
//! ## Contract
//!
//! - `Fn`: the number of trailing path segments two module paths share.
//!
//! ## Limits
//!
//! - One leaf of `DeriveSkyChannel::SkyChannel::Extract::Helper`; the parent module owns
//!   the shared contract.

/// The number of trailing path segments two module paths share.
pub fn Fn(Key:&str, Path:&[String]) -> usize {

	let Key_Segments:Vec<&str> = Key.split("::").collect();

	let mut Common = 0usize;

	while Common < Key_Segments.len()

		&& Common < Path.len()

		&& Key_Segments[Key_Segments.len() - 1 - Common]
			== Path[Path.len() - 1 - Common].as_str()

	{
		Common += 1;
	}

	Common
}
