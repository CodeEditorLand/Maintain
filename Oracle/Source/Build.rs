//! # Oracle::Build: build declarations, members, proxies and imports
//!
//! ## Contract
//!
//! - `InterfaceMembers::Fn`, `ClassMembers::Fn`, `EnumMembers::Fn`,
//!   `Property::Fn`, `Parameters::Fn`, `ImportOf::Fn`, `NameOfExport::Fn` and
//!   `ProxyOf::Fn`: the report row builders over the parsed AST.
//!
//! ## Limits
//!
//! - One category router of `Oracle`; each leaf owns one function.

pub mod ClassMembers;

pub mod EnumMembers;

pub mod ImportOf;

pub mod InterfaceMembers;

pub mod NameOfExport;

pub mod Parameters;

pub mod Property;

pub mod ProxyOf;
