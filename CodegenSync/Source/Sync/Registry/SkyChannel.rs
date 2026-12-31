//! # CodegenSync::Sync::Registry::SkyChannel: the Sky channel mirror from DeriveSkyChannel::SkyChannel
//!
//! ## Contract
//!
//! - `Rows::Fn(LandRoot:&Path) -> Type<Vec<Channel::Struct>>`: read the
//!   `DefineSkyEvents!` table for the variant-to-wire map, scan the Mountain
//!   and Vine Rust call sites through
//!   `DeriveSkyChannel::SkyChannel::Extract::Emit::Rust::Fn` with that table plus the
//!   `SendUserInterfaceRequest` helper scan (`RequestEmits::Fn`), scan the Sky
//!   TypeScript uses through
//!   `DeriveSkyChannel::SkyChannel::Extract::Listen::TypeScript::Fn`, read each Rust
//!   file's `...::<Module>::Fn` helper references through
//!   `DeriveSkyChannel::SkyChannel::Extract::Helper::Helpers::Fn` and resolve them
//!   against the scanned files' module paths through
//!   `DeriveSkyChannel::SkyChannel::Extract::Helper::Resolve::Fn` so a live dispatcher
//!   caller is recorded in `EmittedFrom`, join them with
//!   `DeriveSkyChannel::SkyChannel::Extract::Join::Fn`; the rows feed `Render::Fn`,
//!   `ChannelEvent::Rows::Fn` and `Warn::Fn`. `Emit::Rust::Fn` narrows a
//!   `format!("sky://...")` literal prefix (directly or through a local
//!   binding) to the suffix literals named in the module when any match a table
//!   wire, otherwise to every table wire that starts with it, resolves
//!   module-level `const` channels and `match` expressions whose arms name
//!   `sky://` wires, reads `SendNotification::Fn`/`RelayToSky::Fn` channel
//!   arguments, reads an `Emit*` helper's argument-1 channel (`EmitSky(handle,
//!   channel, payload)`) when argument 0 does not resolve, and resolves a
//!   `LogSkyEmit` channel bound by destructuring a tuple-returning helper in
//!   the same module (`let (Channel, Payload) = AlreadyOpenEvent(uri)`);
//!   `Join::Fn` lists each emitting file once per channel. A `//! ## Legacy`
//!   module contributes no rows, and a module-level `const EVENT` wire (a
//!   VSCodeAPI relay tile) contributes one row for that file.
//! - `Render::Fn(Found:&[Channel::Struct]) -> Type<String>`: fill the sibling
//!   `SkyChannels.ts` template through `Render::Template::Fill`: a shared
//!   segment pool over the `EmittedFrom` paths, one path table of segment
//!   indices, the channel name tuple, the DOM mirror pool and positional rows
//!   (`[NameIndex, EmittedFromPathIndices, ListenedFromSky, DomMirrorIndex]`)
//!   decoded at load by `DecodeSkyChannelRow`. `SkyChannelName` derives from
//!   the generated name tuple instead of a second generated union, and the
//!   exported rows keep their names, emitter paths, listener flags, DomMirror
//!   event names and order.
//! - `Warn::Fn(Found:&[Channel::Struct])`: print every channel with an emitter
//!   and no listener, or a listener and no emitter, without dropping it.
//! - `MUST` every channel name come from parsed syntax or the event table,
//!   never from a regex over the file text (mechanism: the extract calls and
//!   `RequestEmits::Fn`'s `syn` parse).
//! - `MUST` key the rendered mirror through
//!   `Generator::Codegen::Engine::Emit::Skip` in `Sync::Run::Fn` on the
//!   canonical row digest plus the authored template source digest, with
//!   renderer identity/version `CodegenSync::Sync::Registry::SkyChannel::Render/1`
//!   and the Sync producer: a hit skips the template fill while the scanned
//!   rows still reach `ChannelEvent` and the warnings (mechanism: the one
//!   `Emit::Skip::Begin`).
//! - `MUST` fail on an unreadable file (mechanism: `Read::Fn`).
//! - `MUST NOT` write; the caller owns the pre-render, dry-run and write
//!   decision (mechanism: `Rows::Fn` returns rows and `Render::Fn` returns the
//!   template text).
//!
//! ## Limits
//!
//! - Does not prove a call site runs in the selected entry; a syntactic use is
//!   the evidence it records.
//! - `RequestEmits::Fn` resolves the `SendUserInterfaceRequest` channel
//!   argument only when it is a literal, a `SkyEvent::Enum::<Variant>.AsStr()`
//!   path or a local `let` binding to one of those; a parameter passed through
//!   another wrapper is invisible.
//! - A tuple-returning helper is resolved only when it is defined in the same
//!   module and its tuple is the block's last expression; a helper imported
//!   from another module or returning a named struct is invisible.
//! - A dynamically formatted channel is narrowed to the suffix literals named
//!   in the module (doc comments included) when any match a `SkyEvent` wire; a
//!   module with no matching suffix literal falls back to every `SkyEvent` wire
//!   sharing the literal prefix. A suffix supplied only by a caller is not
//!   recovered, so the prefix can over- or under-approximate the concrete
//!   channel.
//! - A helper reference resolves only when at least two module path segments
//!   suffix-match a scanned emitting file's path (after
//!   `Configuration/Source/`, without `.rs`, with `::` separators), longest
//!   suffix first; a reference through an alias, a shorter path, a module
//!   outside the scanned tree or a module whose only emits are legacy is
//!   invisible, while a function-pointer table entry or a path that never
//!   executes still counts as a caller.
//! - Does not type-check the rendered TypeScript; the shared write stage gates
//!   each changed `.ts` output once at its real path.
//!
//! Because: both sides of a channel are derived from their own syntax, so the
//! build can render the mirror without a human running a generator.
//!
//! Schema index: `SkyChannel` declares its children and owns no definition of
//! its own.

pub mod Constants;

pub mod Render;

pub mod Warn;
