//! # Codegen::Sync::Registry::SkyEvent: the Sky event mirror from Derive::Channel
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path) -> Type<Artefact::Struct>`: render the
//!   `DefineSkyEvents!` table through `Codegen::Sync::Mirror`
//!   (`Generator::Codegen::Engine::Table::Render`: the rows are a
//!   `Model::Value::Enum::Object_Spaced` patched into the `default` table at
//!   its OXC span) with the Sky event destination, aliases and `satisfies`
//!   type.
//! - `MUST` read the alias pairs from the Common source's `const Aliases`
//!   through `Derive::Channel::Extract::Aliases::Fn`, never from a local copy
//!   (mechanism: the one `Extract::Aliases::Fn` call in `CommonAliases::Fn`).
//! - `Raw::Fn(LandRoot:&Path) -> Type<Vec<Event::Struct>>`: the same table with
//!   the Rust variant spelling, for consumers that resolve a
//!   `SkyEvent::Enum::<Variant>` path in Rust source.
//! - `Spelled::Fn(LandRoot:&Path) -> Type<Vec<Event::Struct>>`: the same table
//!   with the TypeScript property spelling, for consumers that match a
//!   `SkyEvent.<Variant>` reference in TypeScript source.
//! - `MUST` derive the rows from `Derive::Channel::Extract::Fn::Fn` with the
//!   `DefineSkyEvents` macro, never from a regex over the file text (mechanism:
//!   the one `Mirror::Rows::Fn` call).
//! - `MUST` refuse an empty table naming the source path (mechanism: the
//!   `Mirror::Rows::Fn` check).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - Does not verify the Common `RustAndTypeScriptTablesAgree` test's mirror;
//!   the test remains the cross-check.
//! - Does not type-check the rendered TypeScript; the shared write stage gates
//!   each changed `.ts` output once at its real path.
//!
//! Because: the mirror and the listener scan read one derived table, so the
//! alias spelling has a single owner.
//!
//! Schema index: `SkyEvent` declares its children and owns no definition of
//! its own.

mod CommonAliases;

pub(crate) mod Constants;

pub mod Fn;

pub mod Raw;

pub mod Spelled;
