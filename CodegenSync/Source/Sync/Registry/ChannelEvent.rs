//! # CodegenSync::Sync::Registry::ChannelEvent: the Wind channel-event bridge from derived facts
//!
//! ## Contract
//!
//! - `Rows::Fn(LandRoot:&Path, Emitted:&[Channel::Struct]) ->
//!   Type<Vec<Row::ChannelEventRowRow>>`: resolve the authored channel-event
//!   policy bindings against the Sky event table (`SkyEvent.rs` variant →
//!   wire), the channel registry (`Channel.rs` channels plus `Route`
//!   aliases/predicates) and the Mountain `sky://` emit set, returning one row
//!   per binding.
//! - `Fn::Fn(LandRoot:&Path, Emitted:&[Channel::Struct]) ->
//!   Type<Artefact::SyncArtefact>`: render
//!   `Element/Wind/Source/IPC/Generated/ChannelEvent.ts` from `Rows`.
//! - `MUST` resolve every wire from the `DefineSkyEvents` table through
//!   `DeriveChannel::Channel::Extract::Fn::Fn`, never from a literal or a regex
//!   over the file text (mechanism: the `Mirror::Rows::Fn` call).
//! - `MUST` render through the sibling `ChannelEvent.ts` skeleton and the
//!   TypeScript `Syntactic::TypeScript::Machine`: the nested `ChannelEventRows`
//!   object is composed as a `Model::Value::Enum::Object` and patched at its
//!   OXC span (mechanism: one `Machine::Entry::Render::Fn` call).
//! - `MUST` refuse a binding whose SkyEvent variant, channel name or emitted
//!   wire is unknown, naming the binding (mechanism: the three checks in
//!   `Rows::Fn`).
//! - `MUST NOT` own payload reshapers; `ChannelEvent.ts` keeps the `Map`
//!   functions as authored policy and merges them over these rows.
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - The channel → event-method → SkyEvent-variant binding is authored policy
//!   (`Bindings::Const`); only the wire, channel existence and emitter
//!   existence are derived. No source carries the semantic method-to-event
//!   name.
//! - Does not type-check the rendered TypeScript; the shared write stage gates
//!   each changed `.ts` output once at its real path.
//!
//! Because: the wire spelling and the emitter check are derived facts, so a
//! renamed Sky event or removed Mountain emit fails generation instead of
//! silently leaving a dead subscription in Wind.
//!
//! Schema index: `ChannelEvent` declares its children and owns no definition of
//! its own.

mod Binding;

mod Bindings;

pub mod Constants;

pub mod Fn;

mod Render;

pub mod Row;

pub mod Rows;
