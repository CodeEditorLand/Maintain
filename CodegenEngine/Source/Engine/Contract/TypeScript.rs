//! # CodegenEngine::Engine::Contract::TypeScript: the projection a consumer imports
//!
//! ## Contract
//!
//! - `Fn(Record:&Operation) -> Result<String, Vec<String>>`: render the
//!   generated TypeScript module for one extracted operation through the
//!   TypeScript machine, with the channel name, channel-to-route mapping and
//!   operation facts as typed `as const` declarations.
//! - `MUST` declare the wire prefix once, in `WirePrefix` (Land policy, not an
//!   upstream fact).
//! - Refuses an identity that is not `VSCode.<channel>.<method>` (mechanism:
//!   `Parts` returns `Result<_, Vec<String>>`).
//!
//! ## Limits
//!
//! - Does not verify the generated module type-checks.
//! - Does not write the file; `CodegenEngine::Engine::Contract::Fn::Fn` owns
//!   placement.
//!
//! Because: Wind writes `localFilesystem` and `"stat"` by hand today, so a
//! generated module makes the source the authority instead of four copies
//! that drift.
//!
//! Implementation detail: `WirePrefix` and `Parts` are used by `Fn` alone.
//!
//! Schema index: `TypeScript` declares its children and owns no definition of
//! its own.

pub mod Fn;

mod Parts;

mod WirePrefix;
