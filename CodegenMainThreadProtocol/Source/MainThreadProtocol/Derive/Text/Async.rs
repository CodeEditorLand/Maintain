//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Text::Async: test whether a return type is async
//!
//! ## Contract
//!
//! - `Fn(ReturnType:&str, ReturnOptionalThenable:bool) -> bool`: true for an
//!   optional thenable or a `Promise`/`Thenable` return type.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Derive::Text`;
//!   the parent module owns the shared contract.

/// Tell whether a return type is asynchronous.
pub fn Fn(ReturnType: &str, ReturnOptionalThenable: bool) -> bool {
	ReturnOptionalThenable
		|| ReturnType.starts_with("Promise")
		|| ReturnType.starts_with("Thenable")
}
