//! # Codegen::Generator::LanguageFeatureSurface: emit Mountain's ProviderType language-feature surface map
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the typed
//!   language-feature schema fact (`Store::Upstream::VSCodeSchema`) and protocol
//!   fact (`Store::Upstream::VSCodeProtocol`) plus the Common `ProviderType`
//!   enum and the typed policy (`Policy::Authored`: the variant -> schema field,
//!   provide-method and prepare-method tables), derive the `ProviderType` ->
//!   `VSCodeAPI/languages/<method>` map and gate every identifier against the
//!   schema and the `ExtHostLanguageFeaturesShape` methods (`Derive`), render
//!   `Element/Mountain/Configuration/Generated/Surface/ILanguageFeaturesService.rs`
//!   (`Render`) and write it through `Codegen::Engine::Emit::Write` only when
//!   bytes differ and `DryRun` is false.
//! - `MUST` derive the surface method for each mapped variant from the schema
//!   field's `languages.register*` method, never from a hand-typed surface
//!   (mechanism: `Derive::Resolve_Method`).
//! - `MUST` gate every emitted identifier: the artifact is a schema interface
//!   name, every map key a schema field, every surface method a schema method
//!   and every provide/prepare method an exact `ExtHostLanguageFeaturesShape`
//!   `$` method.
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`).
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
//! - Does not compile-check the rendered Rust beyond `Hosted::Code::Pretty`; the
//!   Rust compile happens in Mountain.
//!
//! Schema index: `LanguageFeatureSurface` declares its children and owns no
//! definition of its own.

pub mod Constants;

pub mod Derive;

pub mod Fn;

pub mod Policy;

pub mod Render;