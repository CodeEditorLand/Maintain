//! # Contract: the folded cross-language Rust<->TypeScript contract codecs
//!
//! ## Contract
//!
//! - `Facts::Types()` is the one authored schema/IDL for the stringly-typed
//!   contracts that are not Common DTO families: StatusBar, SourceControl,
//!   Storage, Terminal, Task, Debug, Notebook, Comments, Webview,
//!   Authentication, Telemetry, TreeView, Output, Configuration, Workspace,
//!   Chat and Testing. It lives in typed Rust, not an internal JSON file.
//! - `Render` emits two typed projections from that schema: the split
//!   TypeScript layout under
//!   `Element/Common/TypeScript/Generated/Contract/CrossLanguage/` (`Shared.ts`
//!   owns the `Codec`/`JSONValue` surface and cross-family DTO types;
//!   `CodecRuntime.ts` owns the compact positional codec runtime that imports
//!   the `Expect*`/`FailBoundary` helpers from the shared Common Boundary
//!   owner; one `<Family>.ts` module holds each contract family's interfaces
//!   plus compact positional `Define_Codec`/`Define_Tuple_Codec` rows whose
//!   strict `encode`/`decode` bodies live in the runtime) with the
//!   compatibility barrel
//!   `Element/Common/TypeScript/Generated/Contract/CrossLanguage.ts`
//!   re-exporting `Shared` and every family module (not the internal runtime
//!   module), and
//!   `Element/Common/Configuration/Source/Generated/Contract/CrossLanguage.rs`
//!   (serde DTOs with camelCase wire names, snake_case fields, aliases and a
//!   round-trip test module).
//! - The separate `Maintain.Contract.CrossLanguage` domain, certificate and
//!   `Contract` CLI verb are retired. The one owner is `Maintain.Codegen.DTO`
//!   (`Derivation::DTO`): its domain calls `Derive::Fn`, renders the shared
//!   module, every family module and the compatibility barrel through
//!   `Render::{TypeScript_Runtime, TypeScript_Shared, TypeScript_Family,
//!   TypeScript}` plus the Rust module through `Render::Rust::Fn`, attaches
//!   `Render::Invariants::Fn` to the DTO certificate and lists every artifact in
//!   its ledger row.
//! - `Derived::Rows`/`Publish` project the typed schema into the
//!   `Kind::CrossLanguage` redb table at the DTO emit boundary.
//!
//! ## Limits
//!
//! - The generated Rust module is wired as
//!   `Common::Generated::Contract::CrossLanguage`; Mountain/Vine Output
//!   producers construct its structs.
//! - `json` slots are opaque `serde_json::Value` / `JSONValue`; the shared URI
//!   codec owns their inner shape.
//! - Bump `Derivation::DTO::Domain_Version` when the renderer or schema
//!   semantics change the emitted bytes.

pub mod Derive;

pub mod Derived;

pub mod Facts;

pub mod Families;

pub mod Model;

pub mod Render;

#[cfg(test)]
mod Tests;
