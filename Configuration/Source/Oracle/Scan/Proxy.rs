//! # Oracle::Scan::Proxy: one `createProxyIdentifier` binding
//!
//! ## Contract
//!
//! - `Struct`: one `createProxyIdentifier<Shape>('Name')` binding.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Scan`; the parent module owns the shared contract.

/// One `createProxyIdentifier<Shape>('Name')` binding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Struct {

	/// The object binding the proxy, when it sits in an object literal.
	pub Context:String,

	/// The object property name holding the proxy.
	pub Property:String,

	/// The proxy identifier name.
	pub Proxy:String,

	/// The proxy shape type argument.
	pub Shape:String,

	/// The proxy call's source span and digest.
	pub Evidence:Evidence,
}

use serde::Serialize;

use crate::Oracle::Record::Evidence::Struct as Evidence;
