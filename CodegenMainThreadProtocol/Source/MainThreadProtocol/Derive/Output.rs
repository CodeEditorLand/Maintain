//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Output: the pure derived MainThread protocol rows and render inputs
//!
//! ## Contract
//!
//! - `Struct`: bundles the derived method rows, raw method table, shape rows,
//!   protocol digest, provenance, method table, legacy rows, counters and typed
//!   store rows consumed by `Render::TypeScript::Fn` and `Publish::Shared::Fn`.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Derive`; the
//!   parent module owns the shared contract.

/// Pure derived MainThread protocol rows plus the render inputs they carry.
pub struct Struct {
	pub Rows: BBTreeMap<String, Value>,

	pub Raw_Method_Table: BBTreeMap<String, Value>,

	pub Shape_Rows: Map<String, Value>,

	pub Protocol_Digest: String,

	pub Provenance: Value,

	pub Method_Table: BBTreeMap<String, String>,

	pub Legacy_Payload_Aliases: BBTreeMap<String, String>,

	pub Legacy_Wire_Table: Map<String, Value>,

	pub SCM_Surfaces: Vec<String>,

	pub Ambiguous_Names: Vec<String>,

	pub Drift_Methods: Vec<String>,

	pub Stock_Count: usize,

	pub Mountain_Count: usize,

	pub Split_Count: usize,

	pub Await_Renderer_Count: usize,

	pub Reply_Routing_Count: usize,

	pub Authored_Ownership_Count: usize,

	pub Store_Rows: Vec<Store::Derived::Row::DerivedRowType>,
}

use bbtree::unsync::BBTreeMap;
use serde_json::{Map, Value};
