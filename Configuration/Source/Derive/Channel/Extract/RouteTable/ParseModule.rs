//! # Derive::Channel::Extract::RouteTable::ParseModule: Parse one module file under the Land root.
//!
//! ## Contract
//!
//! - `Fn`: parse one module file under the Land root, naming the relative path
//!   in errors.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Channel::Extract::RouteTable`; the parent module owns
//!   the shared contract.

use std::path::Path as StdPath;

/// Parse one module file under the Land root, naming the relative path in
/// errors.
pub(super) fn Fn(
	LandRoot:&StdPath,

	Relative:&str,
) -> Result<syn::File, Vec<String>> {
	let At = LandRoot.join(Relative);

	let Text = std::fs::read_to_string(&At)
		.map_err(|Why| vec![format!("{Relative}: {Why}")])?;

	syn::parse_file(&Text).map_err(|Why| vec![format!("{Relative}: {Why}")])
}
