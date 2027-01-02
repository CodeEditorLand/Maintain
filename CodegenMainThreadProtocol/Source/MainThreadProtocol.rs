//! # CodegenMainThreadProtocol::MainThreadProtocol: emit the Cocoon MainThread wire, ownership and parameter-shape table
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the typed Rest
//!   protocol rows (`Store::Upstream::VSCodeProtocol` in
//!   `Target/Knowledge.redb`) and the typed authored policy owner
//!   (`CodegenMainThreadProtocol::MainThreadProtocol::Policy::Authored`),
//!   derive one row for every upstream `MainThread*Shape` method, declared or
//!   inherited through upstream interface heritage (wire name, ownership,
//!   parameter shape, payload mapping), in the pure `Derive::Rows::Fn` step, render
//!   the TypeScript module through `Render::TypeScript::Fn` wrapped in
//!   `Emit::Skip::Fn` keyed
//!   on the already-computed `Source_Digest` (protocol facts plus policy
//!   source), the renderer identity/version and the producer, and write
//!   `Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts` through
//!   `Generator::Codegen::Engine::Emit::Write` only when bytes differ and
//!   `DryRun` is false; the shared write stage gates the changed `.ts` output
//!   once at its real path. A pre-render hit whose existing output still
//!   matches its recorded SHA-256 skips `Render` and the write and reports
//!   unchanged; a miss renders, writes and records the pre-render marker on a
//!   real run.
//! - `Derive::Rows::Fn` is the pure derivation: it validates facts and policy,
//!   reads the stock MainThread customers, and returns the method rows, raw
//!   method contracts, shape rows, provenance and typed derived rows;
//!   `Render::TypeScript::Fn` only formats those values into the TypeScript
//!   text. The pre-render skip wraps only `Render::TypeScript::Fn`, so a hit
//!   never changes the derived rows or their
//!   publication and never adds a cache file or table (mechanism: one
//!   `Hosted::Stage::Cache` pre-render marker keyed by `Source_Digest`,
//!   renderer identity/version and producer).
//! - `Fn::Fn` derives and publishes the same derived rows into the shared redb
//!   derived-knowledge store (`<LandRoot>/Target/Knowledge.redb`,
//!   `Kind::MainThreadProtocol`) through `Store::Derived::Publish::Fn` on every
//!   real run (`DryRun` false), including a pre-render hit. One row per
//!   protocol method id (`Shape/Method`) carries `Direction`, `Request`,
//!   `Response`, `ParameterShape` (text list), `Owner`, `Policy`, `Async`
//!   (flag), `Channels` (text list) plus `Shape`, `Method`, `Wire`,
//!   `TypeNames`, `ReturnVoid`, `Event`, `Register`, `Payload`, `RawRelay`,
//!   `MountainForward`, `StockReply`, `MountainReply`, `RequiresReplyRouting`,
//!   `EventForwarding`, `Refresh`, `SideEffect`, `ProviderIDOwner`,
//!   `ObjectKey`, `Guard` and `Origin`; provenance is
//!   `Maintain.Codegen.MainThreadProtocol` and the source digest is the SHA-256
//!   of the protocol facts and the typed policy owner source. A dry run never
//!   writes the store and may skip `Render::TypeScript::Fn` entirely on a
//!   pre-render hit
//!   through the same marker without recording.
//! - No JSON artifact is emitted for the protocol table: the Rest protocol
//!   facts and the typed policy owner are inputs only, and the typed TypeScript
//!   projection stays the compile-time consumer surface.
//! - The emitted module keeps the `MainThreadMethodRows`,
//!   `MainThreadRawMethodContracts` and `MainThreadMethodTable` exports, but
//!   the two row tables are emitted as positional value arrays
//!   (`MainThreadMethodRowValues`, `MainThreadRawMethodContractValues`) and
//!   decoded at load by the thin `DecodeMainThreadMethodRow` and
//!   `DecodeMainThreadRawMethodContract` helpers into the same exported row
//!   objects; `MainThreadParameterShapes` and `MainThreadPayloadByMethod` are
//!   derived at load from `MainThreadMethodRows` (plus the small
//!   `MainThreadLegacyPayloadAliases` table for legacy payload-only aliases),
//!   so the field names, parameter-shape and payload tables are never emitted
//!   twice.
//! - The positional arrays share one deduplicated string pool
//!   (`MainThreadProtocolStringPool`: strings used more than once become
//!   numeric indices) plus compact payload and guard pools; the
//!   `DecodeMainThreadProtocolString`, `DecodeMainThreadPayload`,
//!   `DecodeMainThreadGuard` and row decoders reconstruct fresh row objects,
//!   payload mappings, guards, provider owners and refresh routes with the same
//!   values, order and types.
//! - The emitted module also carries `MainThreadShapeRows` (one row for every
//!   upstream `MainThread*` shape, including the three method-less shapes) and
//!   `MainThreadProtocolDigest` (SHA-256 over the canonical MainContext method
//!   rows `Surface\tMethod\tRelay\tRest:extHost.protocol:<Surface>/<Method>\
//!   n`), so Cocoon's `Protocol/MainContext/Inventory.ts` derives its inventory
//!   from this module alone.
//! - `MUST` refuse an unreviewed MainThread shape, a stale wire override or
//!   legacy row, a payload mapping whose argument index is out of range without
//!   an explicit `AllowOutOfRangeArguments` drift flag, an ambiguous bare-name
//!   payload mapping, an unclassified or implicit `Split` ownership, and a row
//!   that raw-relays and Mountain-forwards without an explicit non-overlapping
//!   side-effect contract (mechanism: collected `Errors` return
//!   `Enum::Manifest` before rendering).
//! - `MUST` derive every row from facts plus the typed policy, never from the
//!   committed generated module (mechanism: only facts and policy are read).
//! - `MUST` include methods inherited through the upstream
//!   `VSCodeProtocolShape::Extends` heritage closure (transitive, own
//!   declarations winning) using the declaring interface's method signature and
//!   the owner/relay/reply/guard policy derived from the declaring interface;
//!   the inheriting shape supplies the row shape, object key and provider
//!   namespace, and the declaring fact supplies the target shape's channel.
//! - `MUST NOT` write or record a pre-render marker in a dry run (mechanism:
//!   `Emit::Skip::Fn` and `Emit::Write` receive `DryRun`, and `Ticket::Record`
//!   is a no-op on a dry run).
//!
//! ## Limits
//!
//! - Does not switch Relay runtime imports; the Cocoon runtime owner wires
//!   `RelayMethod`/`RelayParameters` to the generated module.
//! - Does not compile-check the rendered TypeScript itself; the shared write
//!   stage gates the changed `.ts` output once at its real path.
//! - The derived rows carry the ownership/wire/payload decisions already
//!   derived here; they do not replace the typed TypeScript projection.
//! - The pre-render material is the protocol facts plus policy source digest;
//!   the shared pre-render configuration also covers the renderer, write stage
//!   and machine source trees. Stock customer inference reads the pinned
//!   upstream tree under `Dependency/Microsoft/Dependency/Editor`.
//! - Not yet compiled or registered in a built Maintain binary in this lane;
//!   registration is in `Generator.rs`, `Engine/Verb.rs`, `Engine/Run.rs` and
//!   `Engine/All/Operations.rs`.
//!
//! Schema index: `MainThreadProtocol` declares its children and owns no
//! definition of its own.

mod Constants;

pub mod Contract;

pub mod Derive;

pub mod Fn;

pub mod Policy;

pub mod Publish;

pub mod Render;

#[cfg(test)]
mod Tests;
