//! # CodegenDTOModel::Model: the shared DTO domain identity
//!
//! ## Contract
//!
//! - `Domain_ID`, `Domain_Version`, `Producer`, `Regen`: the stable DTO
//!   derivation identity and provenance stamps.
//! - `Provenance_Generator()`: the one Hosted provenance generator built from
//!   those constants.
//! - `MUST` keep one owner for these values; Contract and the DTO
//!   derivation/generator read them without depending on each other.
//!
//! ## Limits
//!
//! - Identity only; no rendering or derivation logic.

/// Stable domain id, also the generation-ledger generator id.
pub const Domain_ID: &str = "Maintain.Codegen.DTO";

/// Semantic version recorded in the certificate; bump when output can change.
pub const Domain_Version: &str = "dto/8";

/// Producer stamped into the generated banners and the certificate.
pub const Producer: &str = "Maintain Codegen DTO";

/// Exact regeneration command recorded in the certificate.
pub const Regen: &str = "cargo run -q -p Maintain -- Codegen DTO";

/// The shared provenance identity of this generator.
pub fn Provenance_Generator() -> Hosted::Provenance::Emit::Generator {

	Hosted::Provenance::Emit::Generator::New(
		Producer,

		Domain_Version,

		Domain_ID,

		Regen,
	)
}
