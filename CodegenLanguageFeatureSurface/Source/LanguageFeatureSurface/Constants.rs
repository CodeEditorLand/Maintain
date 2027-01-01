//! # CodegenLanguageFeatureSurface::LanguageFeatureSurface::Constants: the language-feature surface generator locations and identity
//!
//! ## Contract
//!
//! - `Facts_*`: the upstream fact labels the generator reads.
//! - `ProviderType_Source`: the Common `ProviderType` DTO source path relative
//!   to the Land root.
//! - `Interface` and `Shape`: the schema interface and protocol shape names.
//! - `Target`: the generated output path relative to the Land root.
//! - `Producer`: the provenance banner producer of
//!   `Maintain.Codegen.LanguageFeatureSurface`.
//!
//! ## Limits
//!
//! - Literal labels only; the generator owns every read and write.

/// The upstream language-feature schema fact input label.
pub const Facts_Schema: &str = "Target/Knowledge.redb#Upstream.VSCodeSchema";

/// The upstream protocol fact input label.
pub const Facts_Protocol: &str =
	"Target/Knowledge.redb#Upstream.VSCodeProtocol";

/// The Common `ProviderType` DTO source path relative to the Land root.
pub const ProviderType_Source: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/ProviderType.rs";

/// The language-feature schema interface name.
pub const Interface: &str = "ILanguageFeaturesService";

/// The protocol shape that owns the provide and prepare methods.
pub const Shape: &str = "ExtHostLanguageFeaturesShape";

/// Mountain's generated language-feature surface map path.
pub const Target: &str = "Element/Mountain/Configuration/Generated/Surface/ILanguageFeaturesService.rs";

/// The provenance banner producer stamped on the generated map.
pub const Producer: &str = "Maintain Codegen LanguageFeatureSurface";
