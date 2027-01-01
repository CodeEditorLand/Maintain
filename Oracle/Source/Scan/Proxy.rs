//! # Oracle::Scan::Proxy: one `createProxyIdentifier` binding
//!
//! ## Contract
//!
//! - `ScanProxy`: one `createProxyIdentifier<Shape>('Name')` binding.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Scan`; the parent module owns the shared contract.

/// One `createProxyIdentifier<Shape>('Name')` binding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScanProxy {
	/// The object binding the proxy, when it sits in an object literal.
	pub Context: String,

	/// The object property name holding the proxy.
	pub Property: String,

	/// The proxy identifier name.
	pub Proxy: String,

	/// The proxy shape type argument.
	pub Shape: String,

	/// The proxy call's source span and digest.
	pub Evidence: Evidence,
}

/// Validates one ScanProxy row: Context is required.
pub fn Validate_ScanProxy(Body: &ScanProxy) -> Result<(), String> {
	if Body.Context.trim().is_empty() {
		return Err(String::from("OracleScanProxy: Context is required"));
	}

	Ok(())
}

// Canonical OracleScanProxy Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ScanProxyKind,
	"OracleScanProxy",
	ScanProxy,
	Columns = ["Context", "Property", "Proxy", "Shape", "Evidence"],
	Validate = Validate_ScanProxy
);

/// Canonical Container row for one ScanProxy.
pub type ScanProxyContainer = Carrier::Row<ScanProxyKind>;

impl ScanProxy {
	/// Wraps this ScanProxy row as one canonical Container row.
	pub fn As_Container(&self) -> ScanProxyContainer {
		ScanProxyContainer::From_Body(
			format!("OracleScanProxy:{}", self.Context),
			self.clone(),
		)
	}
}

use serde::Serialize;

use crate::Record::Evidence::RecordEvidence as Evidence;
