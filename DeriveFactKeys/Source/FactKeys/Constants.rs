//! # DeriveFactKeys::FactKeys::Constants: the paths, schema tag and channel names
//!
//! ## Contract
//!
//! - `Schema`: the canonical freshness certificate schema tag
//!   `Land.Certificate/1`; `Output_Schema` is the derived key module's own
//!   schema tag recorded in the certificate `Metadata`.
//! - `Domain_ID`, `Version`, `Regen`, `Policy`: the canonical certificate
//!   identity shared with `Derivation::FactKeys::Domain`.
//! - `Generator`: the generator named in the certificate and generated banner.
//! - `ProtocolFact`, `LanguageRouteSource`, `KeysRust`, `Certificate`: the only
//!   inputs and outputs of the generator.
//! - `SCMProtocolChannels`: the two protocol channels the `$scm:` Track family
//!   normalises.
//!
//! ## Limits
//!
//! - Constants only; no logic.

/// Canonical certificate schema tag written into the freshness certificate.
pub const Schema: &str = Hosted::Certificate::Schema;

/// Derivation domain id recorded in the canonical certificate.
pub const Domain_ID: &str = "Maintain.FactKeys";

/// Derivation domain version recorded in the canonical certificate.
pub const Version: &str = "1";

/// Output schema tag of the derived key module, recorded in `Metadata`.
pub const Output_Schema: &str = "Land.FactKeys/1";

/// Exact command that regenerates every output of this generator.
pub const Regen: &str = "cargo run -q -p Maintain -- FactKeys";

/// Commit policy recorded in the canonical certificate.
pub const Policy: &str = "CheckedIn";

/// Generator named in the certificate and generated Rust banner.
pub const Generator: &str = "Maintain FactKeys";

/// Typed protocol fact label published by Rest's fact pass.
pub const ProtocolFact: &str = "Target/Knowledge.redb#Upstream.VSCodeProtocol";

/// Authored route source whose `"language:*"` arms own the bridge channels.
pub const LanguageRouteSource: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/LanguageFeatures/Routing/Route.rs";

/// Generated Rust module consumed by the two bridge re-exports.
pub const KeysRust: &str =
	"Element/Mountain/Configuration/Generated/Fact/Keys.rs";

/// Freshness certificate beside the generated Rust module.
pub const Certificate: &str =
	"Element/Mountain/Configuration/Generated/Fact/Keys.certificate.json";

/// Protocol channels whose methods the `$scm:` Track family normalises.
pub const SCMProtocolChannels: [&str; 2] =
	["MainThreadSCM", "MainThreadQuickDiff"];
