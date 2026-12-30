//! # CodegenTransport::Output::Transport: the generated transport manifest tables
//!
//! ## Contract
//!
//! - `Rust::RenderRust::Fn(Model) -> String`: render the Rust manifest module
//!   `Element/Mountain/Configuration/Generated/Transport/Manifest.rs` from the
//!   derived `Project::Model` as `quote!` tokens printed through
//!   `Hosted::Code::Pretty`: `ENTRY_COUNT`, `CHANNEL_COUNT`, the
//!   `ENTRY_STRINGS`/`CHANNEL_STRINGS` pools, the packed `ENTRY_COLUMNS` and
//!   `CHANNEL_COLUMNS` const tables over
//!   `Common::Transport::Manifest::Entry::Compact::Columns`, the thin
//!   `Entries()` and `Channels()` wrappers over the Common compact builder, and
//!   `Catalog()`.
//! - `Fn::Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: derive the model
//!   through `DeriveTransport::Transport::Fn`, validate it with
//!   `Common::Transport::Manifest::Validate::Manifest`, render the Rust
//!   manifest and both dispatch-graph files, and write each through
//!   `Generator::Codegen::Engine::Emit::Write` only when its bytes differ and
//!   `DryRun` is false; return whether any file changed.
//! - `MUST` derive the rows, never read the committed manifest as input
//!   (mechanism: `DeriveTransport::Transport::Fn` reads only the source tables).
//! - `MUST` reuse the `Common::Transport::Manifest::Entry` types and spellings
//!   (`Wire::AsStr`, `Plane::AsStr`, `PriorityName`) rather than a second enum
//!   table (mechanism: direct type use).
//! - `MUST NOT` splice the generated Rust by hand: every Rust item is a
//!   `quote!` token tree formatted by `prettyplease` (mechanism:
//!   `Hosted::Code::Pretty::Fn`).
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`
//!   and compares without writing).
//! - Refuses a derivation, validation, rendering or write failure as
//!   `Enum::Manifest`.
//!
//! ## Limits
//!
//! - The column tables are static data; `Entries()` and `Channels()` still
//!   allocate the owned rows because `Entry::Transports`, `Channel::Methods`
//!   and `Channel::Events` are owned vectors.
//! - Source rows that are not manifest rows stay in
//!   `DeriveTransport::Transport::Project::Model::Classified`; they are generation-time
//!   diagnostics and are not compiled into the Mountain manifest module.
//! - Does not switch a runtime dispatcher to the generated rows; the manifest
//!   is a declaration table and the adapters consume it later.
//! - Does not verify that a row's handler executes or that a wire is mounted;
//!   the coverage tests check the source-to-manifest relation.
//!
//! Because: the manifest is a pure projection of `Derive::Transport`, so the
//! build and `Codegen --Check` compare the same bytes.
//!
//! Schema index: `Transport` declares its children and owns no definition of
//! its own.

mod Constants;

pub mod Fn;

pub mod Rust;
