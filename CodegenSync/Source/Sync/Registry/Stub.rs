//! # CodegenSync::Sync::Registry::Stub: the channel stub mirror from DeriveChannel::Stub
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path) -> Type<Artefact::Struct>`: read the
//!   `ChannelStub::Table` constant through `DeriveChannel::Stub::Extract::Fn::Fn`,
//!   render `ChannelStubMap.ts` (rows plus the sentinel hydrator) and return
//!   its path and text.
//! - `MUST` sort the rows by `Channel` so the mirror is independent of
//!   declaration order (mechanism: `sort_by`).
//! - `MUST` render through the sibling `ChannelStubMap.ts` skeleton and the
//!   `Syntactic::TypeScript::Machine`: the `StubRows` rows are composed as a
//!   `Model::Value::Enum::Array` of objects and patched at its OXC span
//!   (mechanism: one `Machine::Entry::Render::Fn` call).
//! - `MUST` derive the rows from the syntax-aware extractor, never from a regex
//!   over the file text (mechanism: the one extract call).
//! - `MUST` accept an empty table: every channel served by a Mountain handler
//!   is the burn-down goal (mechanism: no empty check).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - Does not validate that a row's `Methods` text is a JSON object; it is
//!   carried as a TypeScript `Value::Raw` expression and the consumer hydrator
//!   owns the sentinel semantics.
//! - Does not type-check the rendered TypeScript; the shared write stage gates
//!   each changed `.ts` output once at its real path.
//!
//! Because: the stub table is one authored constant, so the build can render
//! the mirror without a human running a generator.
//!
//! Schema index: `Stub` declares its children and owns no definition of its
//! own.

pub mod Constants;

pub mod Fn;

mod Render;
