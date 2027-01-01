//! # Oracle::Module: read one source module into a report
//!
//! ## Contract
//!
//! - `Parse::Fn`, `Sheet::ModuleSheet`, `Node::Enum`, `NodeOf::Fn`,
//!   `VariableOf::Fn`, `Declarations::Fn` and `Variables::Fn`: the OXC parse
//!   entry, the sheet evidence, the declaration-node wrapper and the module
//!   statement readers.
//!
//! ## Limits
//!
//! - One category router of `Oracle`; each leaf owns one item.

pub mod Declarations;

pub mod Node;

pub mod NodeOf;

pub mod Parse;

pub mod Sheet;

pub mod VariableOf;

pub mod Variables;
