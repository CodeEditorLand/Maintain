//! # Derive::Reverse: derive the reverse route rows from protocol facts and senders
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Vec<Route::Struct::Struct>>`: derive one row
//!   per reverse route from four inputs:
//!   - the authored policy in
//!     `Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts`
//!     (`RouteKeyGroups`, `RouteBindings`, `RouteKindOverrides`,
//!     `LegacyAliasGroups`, `DynamicShapeTargets`, `DynamicProxyTargets`,
//!     `IntentionalUnmappedSenders`);
//!   - the Rest protocol facts `proxies.json` and `schemas.json` read through
//!     `Build::Contract::Fact::Read::Fn` (`ExtHost*Shape` and
//!     `MainThread*Shape` methods);
//!   - the Mountain/Vine sender scan in `Sender::Collect::Fn` (the keys
//!     Mountain actually sends and their kinds);
//!   - the literal witness scan in `Sender::Fn::Fn` for `Source`.
//!   It returns `Key`, `Kind`, `Shape`, `Proxy`, `Family`, `HandlerId` and
//!   `Source`, sorted by `Key` then `Kind`. The current table derives 688 rows
//!   (347 notifications, 341 requests) over 684 distinct keys.
//! - `MUST` keep `RouteFacts` out of the derivation input: the committed
//!   `RouteFacts` export is a generated parity output, not a source.
//! - `MUST` derive a target from the protocol index when the key is an
//!   `ExtHost*` method name with one owner or an `ExtHost*$*` alias whose
//!   prefix and method are declared; otherwise `RouteBindings` must name it
//!   (mechanism: `TargetOf`).
//! - `MUST` derive the kind from the sender scan when the scan witnesses one
//!   kind, else from the ext-host method signature (`void` is a notification, a
//!   promise is a request); otherwise `RouteKindOverrides` must name it
//!   (mechanism: `KindsOf` / `Signature_Kinds`).
//! - `MUST` reject a duplicate `(Key, Kind)` row, an unknown `Kind`, an empty
//!   `Shape` or `Proxy`, an unknown `Shape`, a key both sender-derived and
//!   allowlisted, a binding/kind/dynamic entry for an unknown key, and a
//!   dynamic shape/proxy union that disagrees in length or presence (mechanism:
//!   validation loop).
//! - Refuses an unreadable policy or Rest fact table, an empty fact table, a
//!   malformed policy, an ambiguous protocol target, a missing signature
//!   without a kind override, or a validation failure as `Enum::Manifest`
//!   naming the cause.
//!
//! ## Limits
//!
//! - Keys with no Mountain/Vine sender witness are authored in `RouteKeyGroups`
//!   with reasons (legacy aliases, wire aliases, canonical method routes and
//!   legacy `ExtHost*$*` spellings). The sender scan resolves `format!` and
//!   `Target::Enum::<Variant>` but is not a full Rust parser.
//! - Targets whose wire name differs from the ext-host method are authored in
//!   `RouteBindings` with reasons; kinds the signature or sender scan does not
//!   determine are authored in `RouteKindOverrides` with reasons.
//! - Does not execute a route handler or verify the generated TypeScript;
//!   `Codegen::Generator::Reverse` validates the rendered text through OXC.
//!
//! Because: the reverse registry must come from the protocol declarations and
//! the senders Mountain actually has, while the hand table stays authoritative
//! for handler behaviour and the parity test proves the derived metadata still
//! equals it.

#[path = "Reverse/Extract.rs"]
pub mod Extract;

#[path = "Reverse/Fn.rs"]
pub mod Fn;

#[path = "Reverse/Path.rs"]
pub mod Path;

#[path = "Reverse/Project.rs"]
pub mod Project;

#[path = "Reverse/Protocol.rs"]
pub mod Protocol;

#[path = "Reverse/Sender.rs"]
pub mod Sender;

#[path = "Reverse/Validate.rs"]
pub mod Validate;
