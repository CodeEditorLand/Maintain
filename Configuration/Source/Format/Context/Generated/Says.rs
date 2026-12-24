//! # Format::Context::Generated::Says: Whether the head `Text` carries a generator's stamp.
//!
//! ## Contract
//!
//! - `Fn`: Whether the head `Text` carries a generator's stamp.
//!
//! ## Limits
//!
//! - One leaf of `Format::Context::Generated`; the parent module owns the shared contract.

/// Whether the head `Text` carries a generator's stamp.
pub fn Fn(Text:&str) -> bool {
	for Line in Text.lines() {
		let Line = Line.to_ascii_lowercase();

		match Line.contains(crate::Format::Context::Generated::Generated::Const)
			&& crate::Format::Context::Generated::Refusals::Const.iter().any(|Each| Line.contains(Each))
		{
			true => return true,

			false => {},
		}
	}

	false
}
