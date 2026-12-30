//! # Codegen::Generator::Surface::Constants: the surface generator locations and identity
//!
//! ## Contract
//!
//! - `Facts_*`: the upstream fact labels the generator reads.
//! - `*_Target`: the generated output paths relative to the Land root.
//! - `Producer` and `Provenance`: the provenance banner producer and
//!   derived-row provenance of `Maintain.Codegen.Surface`.
//!
//! ## Limits
//!
//! - Literal labels only; the generator owns every read and write.

/// The upstream protocol fact input label.
pub const Facts_Protocol:&str = "Target/Knowledge.redb#Upstream.VSCodeProtocol";

/// The upstream language-feature schema fact input label.
pub const Facts_Schema:&str = "Target/Knowledge.redb#Upstream.VSCodeSchema";

/// The upstream `vscode.d.ts` surface fact input label.
pub const Facts_Dts:&str = "Target/Knowledge.redb#Upstream.VSCodeDTSSurface";

/// Mountain's generated surface table path.
pub const Surfaces_Target:&str =
	"Element/Mountain/Configuration/Generated/Surface/Surfaces.rs";

/// Mountain's generated surface contract path.
pub const Contract_Target:&str =
	"Element/Mountain/Configuration/Generated/Surface/Contract.rs";

/// Mountain's generated module index path.
pub const Module_Target:&str =
	"Element/Mountain/Configuration/Generated/Surface/Module.rs";

/// Mountain's authored override surface table path.
pub const Override_Target:&str =
	"Element/Mountain/Configuration/Override/Surface/Surfaces.rs";

/// The provenance banner producer stamped on every generated surface file.
pub const Producer:&str = "Maintain Codegen Surface";

/// The derived-row provenance of the surface rows.
pub const Provenance:&str = "Maintain.Codegen.Surface";
