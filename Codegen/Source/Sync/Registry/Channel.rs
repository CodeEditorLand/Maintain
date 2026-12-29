//! # Codegen::Sync::Registry::Channel: the channel mirror from Derive::Channel
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path) -> Type<Artefact::Struct>`: render the
//!   `DefineChannels!` table through `Codegen::Sync::Mirror`
//!   (`Generator::Codegen::Engine::Table::Render`: the rows are a
//!   `Model::Value::Enum::Object_Spaced` patched into the `default` table at
//!   its OXC span) with the channel destination, aliases and `satisfies` type.
//! - `MUST` read the alias pairs from the Common source's `const Aliases`
//!   through `Derive::Channel::Extract::Aliases::Fn`, never from a local copy
//!   (mechanism: the one `Extract::Aliases::Fn` call).
//! - `MUST` derive the rows from `Derive::Channel::Extract::Fn::Fn` with the
//!   `DefineChannels` macro, never from a regex over the file text (mechanism:
//!   the one `Mirror::Fn::Fn` call).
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
//! Because: the mirror is a projection of one derived table, so a build can
//! render it without a human running a generator.
//!
//! Schema index: `Channel` declares its children and owns no definition of its
//! own.

mod Constants;

pub mod Fn;
