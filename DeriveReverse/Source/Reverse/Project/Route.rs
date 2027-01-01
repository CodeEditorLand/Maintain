//! # DeriveReverse::Reverse::Project::Route: one reverse route row and one derived fact
//!
//! ## Contract
//!
//! - `Fact`: the derived parity fact (`Key`, `Kind`, `Shape`, `Proxy`) that
//!   `CodegenReverse::Reverse` renders back into the generated `RouteFacts`
//!   section of `ReversePolicy.ts`.
//! - `Struct`: the emitted route row adding `Family`, `HandlerID` and `Source`
//!   to the fact fields.
//! - `MUST` keep the field names PascalCase because the generator serialises
//!   the row directly to the generated TypeScript manifest (mechanism: serde
//!   derives over these names).
//!
//! ## Limits
//!
//! - Does not validate itself; `DeriveReverse::Reverse::Fn::Fn` owns
//!   validation.
//! - Does not carry the route `Run` handler; the registry only emits metadata
//!   while `Protocol/Reverse.ts` keeps the handler behaviour.
//!
//! Because: the parity test compares the emitted metadata with the live hand
//! tables, so the fact and the row must name the same four fields.

#[path = "Route/Fact.rs"]
pub mod Fact;

#[path = "Route/Struct.rs"]
pub mod Struct;
