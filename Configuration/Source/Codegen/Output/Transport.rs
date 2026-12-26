//! # Codegen::Output::Transport: the generated transport manifest tables
//!
//! ## Contract
//!
//! - `Rust::RenderRust::Fn(Model) -> String`: render the Rust manifest module
//!   `Element/Mountain/Configuration/Generated/Transport/Manifest.rs` from the
//!   derived `Project::Model` as `quote!` tokens printed through
//!   `Hosted::Code::Pretty`: `ENTRY_COUNT`, `CHANNEL_COUNT`,
//!   `CLASSIFIED_COUNT`, the `Classified` row struct and `CLASSIFIED` const,
//!   `Entries()` and `Channels()` functions over the
//!   `Common::Transport::Manifest::Entry` types, and `Catalog()`.
//! - `TypeScript::RenderTs::Fn(Model) -> Type<String>`: compose the TypeScript
//!   manifest `Element/Wind/Source/Transport/Generated/Manifest.ts` as typed
//!   `Syntactic::TypeScript::Model::Value::Enum` objects/arrays and patch the
//!   authored `Transport.ts` skeleton's `ENTRY_COUNT`, `CHANNEL_COUNT`,
//!   `CLASSIFIED_COUNT`, `CHANNELS`, `CLASSIFIED` and the typed
//!   `ENTRIES_0..ENTRIES_7` chunk declarations through
//!   `Syntactic::TypeScript::Machine::Entry::Run::Fn` (OXC AST build,
//!   `oxc_codegen` render, round-trip and type-check gate), then validate the
//!   result through `Codegen::Engine::Table::Validate`. The skeleton's
//!   `ENTRIES` declaration spreads those typed chunks.
//! - `Fn::Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: derive the model
//!   through `Derive::Transport::Fn`, validate it with
//!   `Common::Transport::Manifest::Validate::Manifest`, render and validate
//!   both files, and write each through `Codegen::Engine::Emit::Write` only
//!   when its bytes differ and `DryRun` is false; return whether either file
//!   changed.
//! - `MUST` derive the rows, never read the committed manifest as input
//!   (mechanism: `Derive::Transport::Fn` reads only the source tables).
//! - `MUST` reuse the `Common::Transport::Manifest::Entry` types and spellings
//!   (`Wire::AsStr`, `Plane::AsStr`, `PriorityName`) rather than a second enum
//!   table (mechanism: direct type use).
//! - `MUST NOT` splice the generated Rust by hand: every Rust item is a
//!   `quote!` token tree formatted by `prettyplease` (mechanism:
//!   `Hosted::Code::Pretty::Fn`).
//! - `MUST NOT` print or splice TypeScript by hand: every generated value is a
//!   typed `Model::Value` rendered by the TypeScript machine (mechanism:
//!   `Machine::Run`).
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`
//!   and compares without writing).
//! - Refuses a derivation, validation, rendering or write failure as
//!   `Enum::Manifest`.
//!
//! ## Limits
//!
//! - The Rust entries and channels are functions, not consts, because
//!   `Entry::Transports`, `Channel::Methods` and `Channel::Events` are owned
//!   vectors; only the classified rows are a const table.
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

pub mod TypeScript;
