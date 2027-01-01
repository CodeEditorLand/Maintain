//! # DeriveImplementation::Implementation::Path::Mountain::DispatchMatch: The authored Wind IPC dispatch table.
//!
//! ## Contract
//!
//! - `Const`: The authored Wind IPC dispatch table.
//! - `Directory`: The companion module directory the table reads beside the
//!   file.
//!
//! ## Limits
//!
//! - One leaf of `DeriveImplementation::Implementation::Path::Mountain`; the
//!   parent module owns the shared contract.

/// The authored Wind IPC dispatch table.
pub const Const: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs";

/// The companion module directory read beside the dispatch table.
pub const Directory: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch";
