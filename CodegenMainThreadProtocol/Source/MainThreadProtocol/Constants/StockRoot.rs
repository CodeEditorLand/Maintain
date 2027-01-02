//! # CodegenMainThreadProtocol::MainThreadProtocol::Constants::StockRoot: the pinned stock MainThread customer directory
//!
//! ## Contract
//!
//! - `Const`: the pinned upstream `src/vs/workbench/api/browser` directory
//!   scanned for stock MainThread customers.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Constants`;
//!   the parent module owns the shared contract.

/// The pinned stock MainThread customer directory.
pub const Const: &str =
	"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/browser";
