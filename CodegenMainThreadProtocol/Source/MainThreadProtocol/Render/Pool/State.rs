//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::State: the deduplicated pools shared by the positional rows
//!
//! ## Contract
//!
//! - `Struct`: the deduplicated `Strings`, `Payloads` and `Guards` with their
//!   index maps used to emit compact positional values.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool`;
//!   the parent module owns the shared contract.

/// The deduplicated string, payload and guard pools shared by the positional
/// rows.
pub struct Struct {
	pub Strings: Vec<String>,

	pub String_Index: BBTreeMap<String, usize>,

	pub Payloads: Vec<Value>,

	pub Payload_Index: BBTreeMap<String, usize>,

	pub Guards: Vec<Value>,

	pub Guard_Index: BBTreeMap<String, usize>,
}

use bbtree::unsync::BBTreeMap;
use serde_json::Value;
