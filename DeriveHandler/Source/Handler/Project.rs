//! # DeriveHandler::Handler::Project: the handler record and its wire name
//!
//! ## Contract
//!
//! - `Schema`: the record schema string `"Land.Handler.Record/0"` these values
//!   are written against.
//! - Declares the record children `Handler` and `Call` and the derivation
//!   `Wire`.
//!
//! ## Limits
//!
//! - Does not read or parse a module; `Extract` owns the parse.
//! - Does not join the symbol to the router's dispatch table; `Wire` derives
//!   the name from the `handle_*` spelling alone, while `Call` carries the
//!   dispatch arm target `Extract::Join` matches against the exports.

#[path = "Project/Call.rs"]
pub mod Call;

#[path = "Project/Handler.rs"]
pub mod Handler;

#[path = "Project/Wire.rs"]
pub mod Wire;

#[path = "Project/Schema.rs"]
pub mod Schema;
