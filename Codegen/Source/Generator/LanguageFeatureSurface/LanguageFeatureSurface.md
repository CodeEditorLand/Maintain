```rust
//! # Generated::ILanguageFeaturesService: ProviderType language-feature surface map
//!
//! ## Contract
//!
//! - `ILanguageFeaturesService(<ProviderType::Enum>) -> Option<&'static str>`:
//!   the exact `VSCodeAPI/languages/<method>` surface for each mapped
//!   `ProviderType` variant, derived from the `ILanguageFeaturesService` schema
//!   field's `languages.register*` method.
//! - `Provide_Method(<ProviderType::Enum>) -> Option<&'static str>`: the exact
//!   `ExtHostLanguageFeaturesShape` `$provide*` method for the primary provider
//!   call.
//! - `Prepare_Method(<&str>) -> Option<&'static str>`: the exact
//!   `ExtHostLanguageFeaturesShape` method for a prepare operation.
//! - `MUST NOT` be edited by hand: Maintain Codegen LanguageFeatureSurface writes
//!   this file; the next run overwrites it (mechanism: generated output).
//!
//! ## Limits
//!
//! - Variants absent from the typed policy fall through to `_ => None`.
//! - Compiled only with `Surface_Generated`.
//!
//! Schema index: this file declares the generated language-feature surface map.
```
