//! # CodegenProduct::Product::Merge: merge the `Product*` variables into `product.json` and derive `extensionEnabledApiProposals`
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path, DryRun:bool) -> Type<Emit::Struct>`: read
//!   `product.json`, overlay the resolved `Product*` variables onto its parsed
//!   object, derive `extensionEnabledApiProposals` from the shipped built-in
//!   extension manifests, render tab-indented JSON and hand it to
//!   `Generator::Codegen::Engine::Emit::Write`, which compares and writes
//!   unless `DryRun`.
//! - `MUST` write only when the merged text differs and `DryRun` is false
//!   (mechanism: `Emit::Write` byte comparison and `DryRun` flag).
//! - `MUST` preserve every key the existing document holds when its text parses
//!   as a JSON object (mechanism: mutation of the parsed `Data`).
//! - `MUST` grant API proposals only to shipped built-ins and only for the
//!   proposals they declare in `enabledApiProposals` (mechanism:
//!   `Collect_Proposals::Collect` reads the upstream manifests minus the Rest
//!   `BuiltIn` exclusion family, adds the marketplace built-ins pinned by
//!   upstream `product.json` `builtInExtensions`, and overwrites the derived
//!   map on every run).
//! - Refuses an environment resolution or JSON serialisation failure
//!   (mechanism: `Enum::Refused` / `Enum::Manifest` via `Result`).
//!
//! ## Limits
//!
//! - Does not refuse a missing or malformed `product.json`: it starts from an
//!   empty object and a real run writes the merged defaults over it.
//! - Does not read through `Product::Read`, and does not validate the merged
//!   document against a schema.
//!
//! Because: re-serialising normalises key order, the form the crate's
//! manifest writer already emits, and the text comparison keeps a no-op pass
//! from touching the tree.
//!
//! Implementation detail: `Pick` and `Render` are used by `Fn` alone.
//!
//! Schema index: `Merge` declares its children and owns no definition of its
//! own.

mod Constants;

mod Collect_Proposals;

pub mod Fn;

mod Pick;

mod Render;
