//! # DeriveTrack::Track::Extract::Dispatcher::Read: Read and parse one Rust file.
//!
//! ## Contract
//!
//! - `Fn`: read and parse one Rust file.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTrack::Track::Extract::Dispatcher`; the parent module owns
//!   the shared contract.

/// Read and parse one Rust file.
pub fn Fn(Path:&Path) -> Result<File, Vec<String>> {

	Hosted::Code::Parse::Fn(Path)
}

use std::path::Path;

use syn::File;
