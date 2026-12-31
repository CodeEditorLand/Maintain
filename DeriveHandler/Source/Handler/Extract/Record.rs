//! # DeriveHandler::Handler::Extract::Record: the handler records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Collector`, `Wires`, `WireTable`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Record/Collector.rs"]
pub mod Collector;

#[path = "Record/Wires.rs"]
pub mod Wires;

#[path = "Record/WireTable.rs"]
pub mod WireTable;

#[path = "Record/Dispatch.rs"]
pub mod Dispatch;
