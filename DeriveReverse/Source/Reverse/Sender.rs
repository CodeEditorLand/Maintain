//! # DeriveReverse::Reverse::Sender: Mountain/Vine sender evidence for reverse keys
//!
//! ## Contract
//!
//! - `Collect(LandRoot:&Path) -> Type<Found>`: walk
//!   `Element/Mountain/Configuration/Source` for `.rs` files in sorted order,
//!   strip comments, resolve every reverse send call
//!   (`SendNotificationToSideCar`, `SendRequestToSideCar`, Vine
//!   `SendNotification::Fn` / `SendRequest::Fn`, `ProxyCocoon`,
//!   `SendCocoonNotification`, `SendDocumentMetadata`,
//!   `SendTerminalProviderRequest`, `Forward::Request_Method`,
//!   `Forward::Request_Method_With_Handle`, `Hierarchy::Request`,
//!   `Resolve::Fn`, `FallbackMethod`, `DispatchSideCarRequest`, the
//!   language-feature `$provide*`/`$prepare*` literals, the `fs.*` literals and
//!   the `$treeView:*` literals) and return every key with its sender files and
//!   sender kinds.
//! - `Fn(LandRoot:&Path, Keys:&[String]) -> Type<BBTreeMap<String,
//!   Vec<String>>>`: the literal witness scan for `Source`: keep the files that
//!   name a send helper and record each requested key whose quoted literal
//!   appears there.
//! - `MUST` return the file list per key sorted and slash-normalised relative
//!   to the Mountain source tree (mechanism: `sort` and `Relative`).
//! - `MUST` resolve `format!` templates and `Target::Enum::<Variant>` prefixes
//!   so `ProxyCocoon(Target::Enum::ExtHostX, "$method", ...)` yields
//!   `ExtHostX$method` and `SendNotificationToSideCar(...,
//!   format!("ExtHostX${}", Suffix), ...)` yields the expanded key (mechanism:
//!   `Resolve_Format`/`Resolve_Prefix`).
//! - Refuses an unreadable `.rs` file as `Enum::IO` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The Rust scan is a comment-stripping, balanced-parenthesis extractor, not
//!   a Rust parser. A method produced through an expression the resolver does
//!   not understand is ignored; its key must be authored in `RouteKeyGroups` or
//!   its target in `RouteBindings`.
//! - Does not resolve inherited interface methods or trait defaults; the
//!   protocol index records only the declared members.
//! - Does not scan `InvokeProviderMethod::Fn` directly: its method argument is
//!   passed dynamically by `Forward::Request_Method*` and `Resolve::Fn`, whose
//!   literal callers are scanned instead (plus the `InvokeProvider.rs`
//!   `$provide*`/`$prepare*` literal table).
//! - Does not scan `Element/Vine`: Vine client helpers used by Mountain live
//!   under Mountain's `Vine/` subtree and are covered by the walk.
//!
//! Because: the derived route keys must come from what Mountain actually
//! sends, while the literal witness scan keeps the emitted `Source` stable.

#[path = "Sender/Call.rs"]
pub mod Call;

#[path = "Sender/Collect.rs"]
pub mod Collect;

#[path = "Sender/Fn.rs"]
pub mod Fn;

#[path = "Sender/Found.rs"]
pub mod Found;

#[path = "Sender/Patterns.rs"]
pub mod Patterns;

#[path = "Sender/Resolve.rs"]
pub mod Resolve;

#[path = "Sender/Scan.rs"]
pub mod Scan;
