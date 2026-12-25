//! # Derive::Relay: Cocoon Relay's hand-authored method table read as data
//!
//! ## Contract
//!
//! - `Table::Fn(Text, Path) -> Result<Table::Struct, Vec<String>>`: parses
//!   `Protocol/Relay/Value/MethodTable.ts` and reads the `MethodTable` object
//!   literal (`<Shape>/$<method>` -> Mountain wire name), the `ScmSurfaces` set
//!   and the `AmbiguousNames` set as owned records in source order.
//! - `MUST` read every key and value from the object literal itself, never by
//!   scanning the text (mechanism: `Editor::Parse::Fn::Fn` over
//!   `Program.body`).
//! - `MUST` split a key at its first `/` into `Shape` and `Method`; a key
//!   without `/` is refused with `Err` (mechanism: `split_once`).
//! - Refuses a `MethodTable` property whose key or value is not a string
//!   literal, a missing `MethodTable` declaration, and a `ScmSurfaces` or
//!   `AmbiguousNames` declaration that is not `new Set(["..."])` (mechanism:
//!   `Result` and `match`).
//! - `Fallback(Table, Surface, Method) -> String`: mirrors `RelayMethod`: table
//!   hit, then `$scm:` + stripped method for `ScmSurfaces`, then
//!   `<Shape>.<stripped>` for `AmbiguousNames`, else the stripped method.
//! - `MainContext::Fn(Text, Path) -> Result<MainContext::Struct, Vec<String>>`:
//!   reads `Generated/MainContext.ts` `MAIN_CONTEXT_ROWS` shape names and
//!   `MAIN_CONTEXT_METHODS` rows into `Shape -> {Method}` and the method-row
//!   count, so an empty shape still counts as a declared shape.
//! - `Channel::Fn`, `Claims::Fn`, `Routes::Fn`: read Common's `DefineChannels!`
//!   wires, Mountain's generated `EffectClaims::Rows` and Mountain's explicit
//!   `Routes` static literal keys.
//! - `Vocabulary::Struct::Resolve(Wire) -> Option<String>`: a wire resolves
//!   when it equals a `DefineChannels!` wire, equals an `Exact` claim, starts
//!   with a `Prefix` claim, ends with a `Suffix` claim, or equals a literal key
//!   of Mountain's `Routes` static; the returned string is the matching
//!   evidence (`Channel:<wire>`, `Claim:<Domain>:<Pattern>:<Kind>`,
//!   `Route:<wire>`).
//! - `Validate(Table, Context, Vocabulary) -> Report::Struct`: resolves every
//!   table key against `MainContext` and every table value against the wire
//!   vocabulary; a key absent from `MainContext` is reported in `Unresolved`
//!   and a value absent from the vocabulary in `Dangling`, never guessed.
//! - `MUST` preserve the table's declaration order in `Table::Struct::Entry`
//!   and in `Report::Struct::Resolved`/`Unresolved` (mechanism: `Vec` push
//!   order).
//! - Refuses an unparseable TypeScript or Rust source with `Err(Vec<String>)`
//!   prefixed with `Path` (mechanism: `Editor::Parse::Fn::Fn` and `syn`).
//!
//! ## Limits
//!
//! - Does not execute `RelayMethod` or `RelayParameters`; `Fallback` mirrors
//!   only the method-name fallback and does not read `RelayParameters`.
//! - `MainContext` reads the shape names from `MAIN_CONTEXT_ROWS` and the
//!   method rows from `MAIN_CONTEXT_METHODS`; the other shape metadata is not
//!   carried.
//! - `Channel` reads only top-level string literals of the first
//!   `DefineChannels!` invocation; macro-generated wires are invisible.
//! - `Claims` reads only the `Rows` const of `EffectClaims.rs`; `Claims`,
//!   `Kinds`, `Matches` and `Domain` helpers are not evaluated.
//! - `Routes` reads only string literals of the `Routes` static; a
//!   `Store::Foundation::Vocabulary::IPC::<Name>` path key is not resolved to
//!   its wire.
//! - Does not validate a key against Rest's protocol facts beyond the generated
//!   `MainContext` table; an absent key is reported, never inferred. The five
//!   legacy keys `MainThreadOutputServiceShape/$show`,
//!   `MainThreadQuickOpenShape/$showInputBox`,
//!   `MainThreadTerminalServiceShape/$resize`,
//!   `MainThreadTextEditorsShape/$showTextDocument` and
//!   `MainThreadWorkspaceShape/$saveAs` are absent from Rest's
//!   `proxies.json`/`schemas.json`, so they are reported unresolved while their
//!   wire values still resolve against Mountain's vocabulary.
//!
//! Cohesive mechanism: `Table`, `MainContext`, `Channel`, `Claims`, `Routes`,
//! `Vocabulary` and `Validate` are one derivation and its gate; `Fallback` is
//! the pure mirror of the TypeScript fallback the table feeds.

#[path = "Relay/Check.rs"]
pub mod Check;

#[path = "Relay/Record.rs"]
pub mod Record;

#[path = "Relay/Source.rs"]
pub mod Source;
