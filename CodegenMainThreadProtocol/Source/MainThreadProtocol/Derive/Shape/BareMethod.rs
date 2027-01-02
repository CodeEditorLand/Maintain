//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Shape::BareMethod: strip the `$` prefix from a method name
//!
//! ## Contract
//!
//! - `Fn(Method:&str) -> &str`: return the method name without its leading `$`.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Derive::Shape`; the parent
//!   module owns the shared contract.

/// Strip the leading `$` from a protocol method name.
pub fn Fn(Method: &str) -> &str { Method.strip_prefix('$').unwrap_or(Method) }
