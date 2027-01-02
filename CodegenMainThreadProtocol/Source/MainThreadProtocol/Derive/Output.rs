//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Output: the pure derived MainThread protocol rows and render inputs
//!
//! ## Contract
//!
//! - `Struct`: `Struct`: bundles the derived method rows, raw method table, shape rows, protocol digest, provenance, method table, legacy rows, counters and typed store rows consumed by `Render::TypeScript::Fn` and `Publish::Shared::Fn`.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Derive`; the parent module owns the shared contract.

/// Pure derived MainThread protocol rows plus the render inputs they carry.
pub struct Struct {
	Rows: BBTreeMap<String, Value>,

	Raw_Method_Table: BBTreeMap<String, Value>,

	Shape_Rows: Map<String, Value>,

	Protocol_Digest: String,

	Provenance: Value,

	Method_Table: BBTreeMap<String, String>,

	Legacy_Payload_Aliases: BBTreeMap<String, String>,

	Legacy_Wire_Table: Map<String, Value>,

	SCM_Surfaces: Vec<String>,

	Ambiguous_Names: Vec<String>,

	Drift_Methods: Vec<String>,

	Stock_Count: usize,

	Mountain_Count: usize,

	Split_Count: usize,

	Await_Renderer_Count: usize,

	Reply_Routing_Count: usize,

	Authored_Ownership_Count: usize,

	Store_Rows: Vec<Store::Derived::Row::DerivedRowType>,
}

use bbtree::unsync::BBTreeMap;
use serde_json::{Map, Value};
