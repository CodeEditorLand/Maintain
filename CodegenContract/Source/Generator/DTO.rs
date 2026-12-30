//! # CodegenContract::Generator::DTO: the generated Sky DTO declarations and Mountain aliases
//!
//! ## Contract
//!
//! - `RenderTs::Fn(<Family>) -> Type<String>`: render one Common DTO family as
//!   a TypeScript declaration module through the render-only TypeScript machine
//!   (`Syntactic::TypeScript::Machine::Entry::Render_Module::Fn`), which parses
//!   with OXC, applies the typed `Model::Type_Decl` and `Model::Import_Decl`
//!   rows to the OXC AST and renders with `oxc_codegen`; `Eliminated::Fn` gates
//!   the emitted `.ts` once at its real path.
//! - `RenderRust::Fn(<Project>, <Family>) -> Type<String>`: render the Mountain
//!   DTO aliases of one family (`pub type` rows inside a module tree mirroring
//!   the Mountain source paths) from `quote!` tokens through
//!   `Store::Build::Emit::Render::Fn`.
//! - `Fn::Fn(<LandRoot>, <DryRun>) -> Type<bool>`: derive the Common DTO
//!   project through `DeriveDTO::DTO::Derive::Surface::Fn::Fn`, render every
//!   family's Sky and Mountain output, and write each through
//!   `Generator::CodegenEngine::Engine::Emit::Write` only when its bytes differ and `DryRun` is
//!   false; return whether any output changed.
//! - `MUST` read the DTO facts from `Derive::DTO`, never from a second DTO list
//!   (mechanism: one `Project`).
//! - `MUST` build every Sky declaration as typed model rows: `Type_Decl` with
//!   typed `Type_Member` fields and `Type` leaves, plus typed `Import_Decl`
//!   rows; the generator never prints TypeScript type, member or import text
//!   (mechanism: `Machine::Render_Module`).
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`
//!   and compares without writing).
//! - Refuses a derivation, render, parse or write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - The Mountain aliases are declaration rows, not a runtime adapter: a `Mode:
//!   "Adapt"` row still aliases the Common target and the call site owns the
//!   adaptation.
//! - The generated Mountain alias tree is compiled from `Mountain`'s
//!   `Generated_DTO` module tree; the aliases are still a declaration ledger
//!   consumed by the migration, not a runtime adapter.
//! - A serde-tagged data enum is declared as the union of its payload types;
//!   the discriminant key stays with the Rust serde attribute.
//!
//! Because: the family manifest names the DTOs and the Rust source owns their
//! fields, so one derivation feeds the Sky declarations, the Mountain aliases
//! and the parity gate.
//!
//! Schema index: `DTO` declares its children and owns no definition of its own.

mod Alias;

pub mod Constants;

pub mod Fn;

pub mod RenderRust;

pub mod RenderTs;

mod TypeScript;
