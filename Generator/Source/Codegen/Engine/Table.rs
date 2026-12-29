//! # Codegen::Engine::Table: one template for a generated TypeScript table
//!
//! ## Contract
//!
//! - `Render::Fn(Source:&str, Rows:&[(String, String)], Tail:&str) ->
//!   Type<String>`: read the sibling `Table.ts` skeleton, compose the rows as a
//!   TypeScript `Model::Value::Object_Spaced` wrapped in `AsConst`/`Satisfies`,
//!   and run the `Syntactic::TypeScript::Machine` `Read -> Compose -> Validate
//!   -> Render -> Diff` pass over the `export default` declaration named
//!   `default`; the pass is render-only and the shared write stage gates the
//!   emitted `.ts` at its real path.
//! - Callers probe `Codegen::Engine::Emit::Skip` before calling `Render::Fn`
//!   with the canonical row/skeleton material and renderer identity, so an
//!   unchanged table artifact skips this OXC render on a verified cache hit.
//! - `Validate::Fn(Label:&str, Text:&str) -> Type<String>`: read the emitted
//!   TypeScript through the TypeScript machine (OXC parse plus declaration
//!   collisions), then type-check it through `TypeCheck::Gate` (the shared
//!   in-process tsrs session with an in-memory overlay and `--noEmit`) and
//!   return the original text unchanged when both pass.
//! - `ValidateAt::Fn(Label:&str, At:&Path, Text:&str) -> Type<String>`: the
//!   path-aware form; type-checks the text as if it were written at `At` so
//!   relative imports resolve against the real target directory.
//! - Refuses invalid TypeScript as `Enum::Manifest` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not write or compare files; `Codegen::Engine::Emit::Write` and the
//!   generation effect interpreter's `Eliminate` write stage own the write and
//!   byte comparison.
//! - Does not validate row names or values; it renders what it is given.
//! - `Render` parses, round-trips and renders through the TypeScript machine
//!   without type-checking; the shared write stage gates the emitted `.ts`
//!   once at its real path, and `Validate`/`ValidateAt` remain the explicit
//!   validators for a directly written artifact such as the authored policy.
//!
//! Because: `SkyEvent.ts`, `Channel.ts` and the Sky channel mirror share one
//! shape, so one template keeps the banner, spacing and tail constraint in
//! one place.
//!
//! Schema index: `Table` declares its children and owns no definition of its
//! own.

mod Constants;

pub mod Render;

pub mod Validate;

pub mod ValidateAt;
