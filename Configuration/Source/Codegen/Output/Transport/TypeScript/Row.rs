//! # Codegen::Output::Transport::TypeScript::Row: the typed objects of the transport manifest rows
//!
//! ## Contract
//!
//! - `Schema index`: declares `Channel`, `Classified` and `Entry`; owns no
//!   definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Row` declares the Transport TypeScript row helpers.

pub mod Channel;

pub mod Classified;

pub mod Entry;
