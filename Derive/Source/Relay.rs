//! # Derive::Relay: Cocoon's generated MainThread protocol table read as data
//!
//! ## Contract
//!
//! - `Table::Fn(Text, Path) -> Result<Table::RecordTable, Vec<String>>`: parses
//!   `Protocol/Generated/MainThreadProtocol.ts` and reads the
//!   `MainThreadMethodTable` object literal (`<Shape>/$<method>` -> Mountain
//!   wire name), the explicit `MainThreadLegacyWireRows` object literal, the
//!   `MainThreadSCMSurfaces` array and the `MainThreadAmbiguousNames` array as
//!   owned records in source order.
//! - `MUST` read every key and value from the object literal itself, never by
//!   scanning the text (mechanism: `Editor::Parse::Fn::Fn` over
//!   `Program.body`).
//! - `MUST` split a key at its first `/` into `Shape` and `Method`; a key
//!   without `/` is refused with `Err` (mechanism: `split_once`).
//! - Refuses a table property whose key or value is not a string literal, a
//!   missing `MainThreadMethodTable` declaration, and a `MainThreadSCMSurfaces`
//!   or `MainThreadAmbiguousNames` declaration that is not an array literal
//!   (mechanism: `Result` and `match`).
//! - `Fallback(Table, Surface, Method) -> String`: mirrors `RelayMethod`: table
//!   hit, then `$scm:` + stripped method for `SCMSurfaces`, then
//!   `<Shape>.<stripped>` for `AmbiguousNames`, else the stripped method.
//! - `MainContext::Fn(Text, Path) -> Result<MainContext::SourceMainContext,
//!   Vec<String>>`: projects the generated `MainThreadProtocol.ts` table read
//!   by `Record::Table` into `Shape -> {Method}` and the declared method-row
//!   count, excluding the explicit `MainThreadLegacyWireRows` fallback rows.
//!   This is the sole method/ownership/wire inventory; the same generated
//!   `MainThreadProtocol.ts` module also carries `MainThreadShapeRows` (all 89
//!   upstream `MainThread*` shapes, including the three method-less shapes) and
//!   `MainThreadProtocolDigest`.
//! - `Channel::Fn`, `Claims::Fn`, `Routes::Fn`: read Common's `DefineChannels!`
//!   wires, Mountain's generated `EffectClaims::Rows` and Mountain's explicit
//!   `Routes` static literal keys.
//! - `Vocabulary::CheckVocabulary::Resolve(Wire) -> Option<String>`: a wire
//!   resolves when it equals a `DefineChannels!` wire, equals an `Exact` claim,
//!   starts with a `Prefix` claim, ends with a `Suffix` claim, or equals a
//!   literal key of Mountain's `Routes` static; the returned string is the
//!   matching evidence (`Channel:<wire>`, `Claim:<Domain>:<Pattern>:<Kind>`,
//!   `Route:<wire>`).
//! - `Validate(Table, Context, Vocabulary) -> Report::CheckReportRow`: resolves
//!   every table key against the generated `MainThreadMethodRows` inventory and
//!   every table value against the wire vocabulary; a key absent from the
//!   inventory is reported in `Unresolved` and a value absent from the
//!   vocabulary in `Dangling`, never guessed.
//! - `MUST` preserve the table's declaration order in
//!   `Table::RecordTable::Entry` and in
//!   `Report::CheckReportRow::Resolved`/`Unresolved` (mechanism: `Vec` push
//!   order).
//! - Refuses an unparseable TypeScript or Rust source with `Err(Vec<String>)`
//!   prefixed with `Path` (mechanism: `Editor::Parse::Fn::Fn` and `syn`).
//!
//! ## Limits
//!
//! - Does not execute `RelayMethod` or `RelayParameters`; `Fallback` mirrors
//!   only the method-name fallback and does not read `RelayParameters`.
//! - `MainContext` projects only the non-legacy `MainThreadMethodTable` rows of
//!   `MainThreadProtocol.ts`; shapes with zero methods (the three method-less
//!   upstream shapes) are not present in that inventory and are not carried by
//!   this index.
//! - `Channel` reads only top-level string literals of the first
//!   `DefineChannels!` invocation; macro-generated wires are invisible.
//! - `Claims` parses only the legacy `Rows` const shape when given generated
//!   claim text; the canonical claim rows are `Store::Upstream::EffectClaim`
//!   rows (projected into SurfaceDescriptor Effect rows); `Claims`, `Kinds`,
//!   `Matches` and `Domain` helpers are not evaluated.
//! - `Routes` reads only string literals of the `Routes` static; a
//!   `Store::Foundation::Vocabulary::IPC::<Category>::<Name>::Const` path key is
//!   not resolved to
//!   its wire.
//! - Does not validate a key against Rest's protocol facts beyond the generated
//!   `MainThreadMethodRows` inventory; an absent key is reported, never
//!   inferred. The five generated legacy keys
//!   `MainThreadOutputServiceShape/$show`,
//!   `MainThreadQuickOpenShape/$showInputBox`,
//!   `MainThreadTerminalServiceShape/$resize`,
//!   `MainThreadTextEditorsShape/$showTextDocument` and
//!   `MainThreadWorkspaceShape/$saveAs` (`MainThreadLegacyWireRows`) are
//!   explicit legacy policy rows absent from the Rest protocol facts
//!   (`Store::Contract::Proxy`/`Store::Contract::Schema` rows in
//!   `Target/Knowledge.redb`), so they are reported unresolved against the
//!   inventory while their wire values still resolve against Mountain's
//!   vocabulary.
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
