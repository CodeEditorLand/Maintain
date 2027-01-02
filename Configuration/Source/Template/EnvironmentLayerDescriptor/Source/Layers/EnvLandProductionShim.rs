/**
 * # Template::EnvironmentLayerDescriptor::Source::Layers::EnvLandProductionShim: one authored `.env.Land` layer row.
 *
 * @module Template/EnvironmentLayerDescriptor/Source/Layers/EnvLandProductionShim
 */

pub const Const: Layer = Layer {
			File: r#".env.Land.Production.Shim"#,

			Chunks: &[
				Chunk::Text(
					r#"# ===========================================================================
# Land Shim configuration - PRODUCTION OVERLAY.
#
# The development `.env.Land.Shim` enables the audit-only Proxy shim; release
# builds override it here so production ships with the shim disabled.
# ===========================================================================
"#,
				),
				Chunk::Entry {
					Key: r#"TierShim"#,

					Value: r#"None"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductFlavor"#,

					Value: r#""IWTNMMMMMM""#,

					Active: true,
				},
			],

			Sample: Sample::Own(&[
				Chunk::Text(
					r#"# ===========================================================================
# Land Shim configuration - PRODUCTION OVERLAY SAMPLE.
#
# Copy to `.env.Land.Production.Shim` (gitignored) to override the local
# `.env.Land.Shim` (which may enable the audit-only Proxy shim in development).
# Production ships with the shim disabled.
# ===========================================================================

# Shim activation level. Production must not include the experimental shim."#,
				),
				Chunk::Entry {
					Key: r#"TierShim"#,
					Value: r#"None"#,
					Active: true,
				},
				Chunk::Text(
					r#"
# Keep the production flavor marker free of the experimental Shim suffix."#,
				),
				Chunk::Entry {
					Key: r#"ProductFlavor"#,
					Value: r#""IWTNMMMMMM""#,
					Active: true,
				},
			]),
};

use super::super::super::Model::{Chunk, Layer, Sample};
