//! # ServiceGraph::ParseRegisterSingletonCalls: `registerSingleton` calls
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<Call>`: every `registerSingleton(IX, Impl, mode)` call
//!   with a bare identifier first argument. `new SyncDescriptor(Impl, [...],
//!   supportsDelayed)` is reported as `SyncDescriptor(Impl)` with mode `Eager`
//!   unless its third argument is `true` (`Delayed`).
//! - Plain modes: `InstantiationType.Eager` / `false` -> `Eager`,
//!   `InstantiationType.Delayed` / `true` -> `Delayed`,
//!   `InstantiationType.Sync` -> `Sync`, anything else -> `Other`.
//! - `MUST` parse through the shared OXC boundary (`ParseFile::Fn`), so a
//!   function declaration is not a call.
//!
//! ## Limits
//!
//! - A first argument that is not a bare identifier is skipped.

/// Parse `registerSingleton` calls from TypeScript/JavaScript text.
pub fn Fn(Text:&str) -> Vec<crate::ServiceGraph::Model::Call> {

	crate::ServiceGraph::ParseFile::Fn(Text, "File.ts").Calls
}
