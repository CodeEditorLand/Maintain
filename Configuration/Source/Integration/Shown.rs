//! # Integration::Shown: the word a report prints for an absent upstream
//!
//! ## Contract
//!
//! - `Fn(Upstream) -> &str`: the word a report prints for an absent upstream.
//!
//! ## Limits
//!
//! - Prints `-` when `Upstream` is `None`.

/// The word a report prints for an absent upstream.
pub(in crate::Integration) fn Fn(Upstream:Option<&str>) -> &str {

	M!(Take_Some_Or(Upstream, Each, "-"))
}
