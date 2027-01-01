//! # DeriveReverse::Reverse::Path::ProtocolModule: the ext-host protocol module the projection selects
//!
//! ## Contract
//!
//! - `Const`: the Rest fact module path whose `ExtHost*` interfaces form the
//!   reverse protocol projection.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Path`; the parent module owns the
//!   shared contract.

/// The Rest fact module path of the ext-host protocol declarations.
pub const Const: &str = "vs/workbench/api/common/extHost.protocol.ts";
