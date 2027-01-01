//! # DeriveChannel::Channel::Extract::RouteTable::ParseModule: Parse one module file under the Land root.
//!
//! ## Contract
//!
//! - `Fn`: parse one module file under the Land root, naming the relative path
//!   in errors.
//!
//! ## Limits
//!
//! - One leaf of `DeriveChannel::Channel::Extract::RouteTable`; the parent
//!   module owns the shared contract.

/// Parse one module file under the Land root, naming the relative path in
/// errors.
pub fn Fn(
	LandRoot: &StdPath,

	Relative: &str,
) -> Result<syn::File, Vec<String>> {
	syn::parse_file(
		&Hosted::Scan::File::Text(&LandRoot.join(Relative))
			.map_err(|Why| vec![format!("{Relative}: {Why}")])?,
	)
	.map_err(|Why| vec![format!("{Relative}: {Why}")])
}

use std::path::Path as StdPath;
