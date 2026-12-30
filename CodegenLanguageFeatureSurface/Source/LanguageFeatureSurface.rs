//! # CodegenLanguageFeatureSurface::LanguageFeatureSurface: emit Mountain's ProviderType language-feature surface map
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the typed
//!   language-feature schema fact (`Store::Upstream::VSCodeSchema`) and
//!   protocol fact (`Store::Upstream::VSCodeProtocol`) plus the Common
//!   `ProviderType` enum and the typed policy (`Policy::Authored`: the variant
//!   -> schema field, provide-method and prepare-method tables), derive the
//!   `ProviderType` -> `VSCodeAPI/languages/<method>` map and gate every
//!   identifier against the schema and the `ExtHostLanguageFeaturesShape`
//!   methods (`Derive`), render
//!   `Element/Mountain/Configuration/Generated/Surface/
//!   ILanguageFeaturesService.rs` (`Render`) and write it through
//!   `Generator::CodegenEngine::Engine::Emit::Skip::Fn` only when bytes differ and `DryRun` is
//!   false.
//! - `MUST` derive the surface method for each mapped variant from the schema
//!   field's `languages.register*` method, never from a hand-typed surface
//!   (mechanism: `Derive::Resolve_Method`).
//! - `MUST` gate every emitted identifier: the artifact is a schema interface
//!   name, every map key a schema field, every surface method a schema method
//!   and every provide/prepare method an exact `ExtHostLanguageFeaturesShape`
//!   `$` method.
//! - The map probes the shared `Hosted::Stage::Cache` through `Emit::Skip::Fn`
//!   with the canonical facts/ProviderType/policy material (the serialized
//!   schema and protocol fact digests, the `ProviderType_Source` file digest
//!   and the `Policy::Path` source digest), its renderer identity/version and
//!   the generator producer before rendering; a hit whose existing output still
//!   has its recorded SHA-256 skips rendering and writing, and a miss renders,
//!   writes through the one write stage and records the pre-render marker on a
//!   real run.
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Skip::Fn` receives
//!   `DryRun` and `Ticket::Record` is a no-op on a dry run).
//! - Refuses an absent or malformed fact, a missing ProviderType enum, an
//!   invalid policy table, a missing schema interface or field, an ambiguous or
//!   absent register method, a naming-gate violation and a write failure as
//!   `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Variants absent from `VariantFields` fall through to `_ => None`; variants
//!   absent from `ProvideMethods` fall through to `_ => None`.
//! - Does not emit JSON or redb rows; the generated Rust map is the consumer
//!   surface.
//! - Does not compile-check the rendered Rust beyond `Hosted::Code::Pretty`;
//!   the Rust compile happens in Mountain.
//!
//! Schema index: `LanguageFeatureSurface` declares its children and owns no
//! definition of its own.

pub mod Constants;

pub mod Derive;

pub mod Fn;

pub mod Policy;

pub mod Render;
