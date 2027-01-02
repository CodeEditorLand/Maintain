//! # Derivation::ReactorDescriptors: derive and validate the Reactor descriptor tables
//!
//! ## Contract
//!
//! - `Domain` is a `Hosted::Derivation::Domain` over the canonical authored
//!   sources: `Common::IPC::Channel`'s `DefineChannels!` table and `Priority`
//!   match (`Channel.rs`, `Priority/Priority.rs`), the compact
//!   `FileRows::ROWS` / `DomainRows::ROWS` policy tables of the canonical
//!   `IPC::CommandDescriptor` owner, and the canonical routing projection
//!   sources of Mountain `IPC::ReactorSchema` (`Canonical`, `Projection`,
//!   `VSCodeDts`, `VSCodeAPI`, `EffectClaim`, `Reverse`). The fingerprint
//!   input list also covers the Store vocabulary tree.
//! - `Derive` parses those sources with `syn` (never pattern-matching source
//!   text) and projects the inventory columns the Mountain compile-time
//!   expansion produces: `wire` from `channel.AsStr()`, `lane` from
//!   `channel.Priority()`, and the fixed `result`/`cancel`/`feature_gate`/
//!   `fallback` columns.
//! - `Output` is the typed inventory (`Tables` → `Rows` → `Args`) plus one
//!   `CheckRow` per retained invariant and a `Problems` list mirroring every
//!   error row. Table invariants are delegated to the single canonical
//!   `Common::IPC::Descriptor::Validate` owner (one `IPC::Descriptor.Validate`
//!   check); and `CanonicalProjection`
//!   proves the routing schema sources project canonical generated
//!   `SurfaceDescriptor` rows through the single `From_SurfaceDescriptor` owner
//!   (dts, effect and reverse collectors call the projection and construct no
//!   descriptor literal or duplicate embedded dts table; `VSCodeAPI` enriches
//!   with typed signatures; `Canonical::Compile` registers dts before
//!   enrichment, effect before RPC and reverse last).
//! - `Provenance` stamps the canonical `Land.Certificate/1` fields with
//!   `Generator = "Maintain ReactorDescriptors"`, the `Gate` regeneration
//!   command and policy `DirectiveOnly` (no artifacts are emitted; the
//!   certificate records the derived inventory and checks).
//! - The domain is registered in `Derivation::Catalog` as
//!   `Maintain.ReactorDescriptors`; `Gate::Derivation::ReactorDescriptorsCheck`
//!   runs it and fails on any error row.
//!
//! ## Limits
//!
//! - This domain projects the derived inventory and delegates table invariant
//!   validation to `Common::IPC::Descriptor::Validate`; handler behavior and
//!   argument decoding stay with the Mountain handlers, decoders and
//!   behavioural tests.
//! - The authored command rows are projected into the inventory; their table
//!   invariants are owned and checked by `Common::IPC::Descriptor::Validate`
//!   rather than duplicated here.
//! - Sources are read as authored Rust; a source that does not parse is a typed
//!   `Error::Fn` refusal, never a silent zero-row success.
//! - The projection check is structural wiring validation over the authored
//!   ReactorSchema sources; row equality with the canonical generated rows is
//!   enforced by the Mountain `ReactorSchema::Test::ProjectionConsistency`
//!   contract, and the canonical rows themselves are certified by the
//!   CodegenTransport provenance gate.
//!
//! ## Hierarchy
//!
//! - Const leaves: Domain_ID, Domain_Version, Generator, Regen_Command, Inputs.
//! - Type leaves: Input (+ New), Argument, Row, Table, Output, Domain (+ Derivation_Domain impl), Table_Kind (private enum), Channel_Entry (+ Parse impl), Source_Argument, Source_Row, Table_Facts, Source_Scan (+ Visit impl).
//! - Function leaves one per former function; `Tests` holds the former inline test module.

pub mod Domain_ID;

pub mod Domain_Version;

pub mod Generator;

pub mod Regen_Command;

pub mod Inputs;

pub mod Input;

pub mod Argument;

pub mod Row;

pub mod Table;

pub mod Output;

pub mod Domain;

pub mod Stamp;

pub mod Table_Kind;

pub mod Channel_Entry;

pub mod Source_Argument;

pub mod Source_Row;

pub mod Derive_All;

pub mod Table_Facts;

pub mod Source_Scan;

pub mod Path_Text;

pub mod Path_Last;

pub mod Scan_Source;

pub mod Require_Projection;

pub mod Reject_Path;

pub mod Projection_Problems;

pub mod Parse_Channels;

pub mod Parse_Priority;

pub mod Parse_Source_Rows;

pub mod Parse_Args;

pub mod Parse_Arg_Source;

pub mod Derive_Table;

pub mod Unwrap_Reference;

pub mod Array_Of;

pub mod Str_Lit;

pub mod Bool_Lit;

pub mod Lit_Usize;

pub mod Path_Last_Ident;

pub mod Call_Last_Ident;

pub mod Expr_Last_Ident;

pub mod Pattern_Names;

#[cfg(test)]
mod Tests;
