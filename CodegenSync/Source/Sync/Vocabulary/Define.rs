//! # CodegenSync::Sync::Vocabulary::Define: the define mirror from Derive::Define
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path) -> Type<Artefact::SyncArtefact>`: read the
//!   `Common::Runtime::Build::Define::Table::Const` constant through
//!   `Derive::Define::Extract::Fn::Fn` (resolving named string constants under
//!   `LandRoot`), render `Defines.ts` (the table plus
//!   `ResolveDefines`) and return its path and text.
//! - `MUST` sort the rows by `Define` so the mirror is independent of
//!   declaration order (mechanism: `sort_by`).
//! - `MUST` derive the rows from the syntax-aware extractor, never from a regex
//!   over the file text (mechanism: the one extract call).
//! - `MUST` refuse an empty table naming the source path (mechanism: empty
//!   check mapped to `Enum::Manifest`).
//! - `MUST` render through the sibling `Defines.ts` skeleton and the TypeScript
//!   `Syntactic::TypeScript::Machine`: the `DefineTable` rows are composed as a
//!   `Model::Value::Enum::Array` of objects and patched at its OXC span
//!   (mechanism: one `Machine::Entry::Render::Fn` call).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - Does not validate `Kind` against the closed union `Dev | Build | Env`
//!   beyond the TypeScript alias it emits.
//! - Does not type-check the rendered TypeScript; the shared write stage gates
//!   each changed `.ts` output once at its real path.
//!
//! Because: the define vocabulary is one authored table, so the build can
//! render the mirror without a human running a generator.
//!
//! Schema index: `Define` declares its children and owns no definition of its
//! own.

pub mod Constants;

pub mod Fn;

mod Render;
