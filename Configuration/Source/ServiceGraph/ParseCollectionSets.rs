//! # ServiceGraph::ParseCollectionSets: instance registration calls
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<CollectionCall>`: `serviceCollection.set(IX, value)` /
//!   `services.set` / `collection.set` (including member-prefixed receivers
//!   such as `options.serviceCollection.set`) with the second argument text
//!   trimmed to 80 characters, and `registerInstance(IX, ...)` reported as
//!   `(instance)`.
//! - `MUST` parse through the shared OXC boundary (`ParseFile::Fn`).
//!
//! ## Limits
//!
//! - A first argument that is not a bare identifier is skipped.

/// Parse instance registration calls from TypeScript/JavaScript text.
pub fn Fn(Text:&str) -> Vec<crate::ServiceGraph::Model::CollectionCall> {

	crate::ServiceGraph::ParseFile::Fn(Text, "File.ts").Sets
}
