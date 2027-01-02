//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Count::AddString: count one string occurrence in the pool census
//!
//! ## Contract
//!
//! - `Fn(Counts:&mut BBTreeMap<String,usize>, Text:&str)`: increment the
//!   occurrence count of the text.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Count`; the
//!   parent module owns the shared contract.

/// Count one string occurrence in the pool census.
pub fn Fn(Counts: &mut BBTreeMap<String, usize>, Text: &str) {
	*Counts.entry(Text.to_string()).or_insert(0) += 1;
}

use bbtree::unsync::BBTreeMap;
