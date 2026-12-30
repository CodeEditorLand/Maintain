//! # DeriveReverse::Reverse::Extract: read the authored policy table
//!
//! ## Contract
//!
//! - `Fn(Text:&str, Path:&str) -> Result<Policy::Struct::Struct, Vec<String>>`:
//!   read each `export const <Name>: <type> = <JSON>;` authored value of
//!   `ReversePolicy.ts`: `RouteKeyGroups` (the keys with no sender witness and
//!   their reasons), `RouteBindings` (authored `Shape`/`Proxy` targets and
//!   reasons), `RouteKindOverrides` (authored route kinds and reasons),
//!   `LegacyAliasGroups` (flattened to its `Methods`), `DynamicShapeTargets`,
//!   `DynamicProxyTargets`, `IntentionalUnmappedSenders` and
//!   `DynamicSenderReasons` (its keys).
//! - `MUST` read only the named top-level `export const` values; the file's
//!   TypeScript type annotations are skipped up to the `=` assignment.
//! - `MUST` refuse an empty reason, an empty key, an empty shape or proxy, an
//!   empty kind list, an unknown kind, or a duplicate entry as
//!   `Err(Vec<String>)` prefixed with `Path` (mechanism: `Result`).
//! - `MUST NOT` read the generated `RouteFacts` export: it is a codegen output,
//!   not a derivation input.
//!
//! ## Limits
//!
//! - The JSON scanner is bracket/quote aware but not a TypeScript parser; it
//!   assumes each consumed value is a JSON array or object and that no
//!   top-level type annotation contains ` = `.
//! - Does not read the audit-only `WorkbenchOnly*` entries,
//!   `TierChannelPrefixes`, `ProtocolShapeAliases` or
//!   `UnmappedProtocolMethods`; the protocol-facts audit in
//!   `Cocoon/Test/Protocol/ReverseAudit.test.ts` owns them.
//! - Does not validate route keys against the protocol facts;
//!   `DeriveReverse::Reverse::Fn::Fn` owns that validation.
//!
//! Because: the authored policy is TypeScript for the audit and JSON values for
//! the generator, so one committed file serves both without a second parser
//! dependency.

#[path = "Extract/Fn.rs"]
pub mod Fn;

#[path = "Extract/JSON.rs"]
pub mod JSON;

#[path = "Extract/Parse.rs"]
pub mod Parse;

#[path = "Extract/Row.rs"]
pub mod Row;
