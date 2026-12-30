//! # DeriveReverse::Reverse::Project::Policy: the authored reverse-route policy
//!
//! ## Contract
//!
//! - `Struct`: the parsed `ReversePolicy.ts` authored policy: the
//!   `RouteKeyGroups` allowlist keys, the `RouteBindings` shape/proxy targets,
//!   the `RouteKindOverrides` kinds, the flattened `LegacyAlias` keys, the
//!   `DynamicShape` / `DynamicProxy` target unions, the
//!   `IntentionalUnmappedSenders` keys and the `DynamicSenders` file keys.
//! - `Binding`: one authored `Shape`/`Proxy` target with its reason.
//! - `Kind`: one authored route kind list with its reason.
//! - `MUST` keep the policy sections that the generator validates or consumes;
//!   the generated `RouteFacts` export is an output and is not parsed here.
//!
//! ## Limits
//!
//! - Does not validate the table; `DeriveReverse::Reverse::Extract::Fn::Fn` owns
//!   parsing and `DeriveReverse::Reverse::Fn::Fn` owns validation.
//! - Does not include the audit-only `WorkbenchOnly*` entries: the generator
//!   does not consume them.
//!
//! Because: one authored file is the shared source for the generator and the
//! audit, while the derived facts are rendered back into its generated
//! `RouteFacts` section.

#[path = "Policy/Binding.rs"]
pub mod Binding;

#[path = "Policy/Kind.rs"]
pub mod Kind;

#[path = "Policy/Struct.rs"]
pub mod Struct;
