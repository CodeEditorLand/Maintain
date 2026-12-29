//! # Codegen::Engine::Emit: one artefact a generator wrote, or would write
//!
//! ## Contract
//!
//! - `Struct`: one artefact, its `Path` and whether its bytes `Changed`.
//! - `Apply::Fn(Effect, DryRun, Store) -> Type<Effect::Apply::Outcome>`: run
//!   one `Store::Build::Generation::Effect::Enum` through `Effect::Apply::Fn`
//!   with the `Eliminated::Stage`; a dry run compares without writing.
//! - `Write::Fn(At, Text, Producer, DryRun, Store) -> Type<Struct>`: build the
//!   `Write` effect for `Text` at `At` and apply it through `Apply`, so the
//!   single Eliminate stage stamps provenance, gates `.ts` through
//!   `Eliminate::Stage::Emit::Form::Fn`, gates `.mts`/`.cts` through
//!   `Table::Validate_At` and `.tsx` through `TypeCheck::Gate`, and compares
//!   bytes.
//! - `Write::Bytes::Fn(At, Bytes, Producer, DryRun, Store)`: the same for an
//!   owned byte buffer, moved into the effect without copying; generators
//!   that stream their output into a `Vec<u8>` use this entry.
//! - `Skip::Begin(LandRoot, At, Producer, Renderer, Material) -> Decision` and
//!   `Skip::Fn(LandRoot, At, Producer, Renderer, Material, DryRun, Render)`:
//!   probe the shared `Hosted::Stage::Cache` before rendering one artifact; a
//!   hit whose existing output still has its recorded SHA-256 returns unchanged
//!   without calling the renderer, while a miss renders, writes through
//!   `Write::Bytes::Fn` and records the pre-render marker on a real run.
//! - `Skip::Ticket::{Record, Record_Bytes}`: publish the written output digest
//!   of one pre-render miss; `Skip::Digest_Material`/`Digest_Rows`/`Digest_File`
//!   and `Source_Digest` build the canonical rows/skeleton and renderer-source
//!   identity.
//! - `MUST` carry only the path and the change answer (mechanism: two-field
//!   struct).
//! - Refuses a count, a message or write behaviour: none has a field
//!   (mechanism: type).
//!
//! ## Limits
//!
//! - `Struct` does not tally emits, explain why a file did not change, or write
//!   anything; the renderer and the generator own those.
//! - `Apply`/`Write` do not render text, choose a path or implement the write
//!   stage; the generator, `Eliminated::Stage` and
//!   `Eliminate::Stage::Emit::Form::Fn` own those.
//! - `Skip` does not render, choose rows or decide correctness beyond the
//!   recorded identity and output digest; the renderer owns its row material
//!   and the shared write stage owns forming, validation and bytes.
//!
//! Because: the dry run and the real run report through one renderer, so
//! both need the same path-plus-changed pair.
//!
//! Schema index: `Emit` declares its children and owns no definition of its
//! own.

pub mod Apply;

pub mod Skip;

pub mod Struct;

pub mod Write;
