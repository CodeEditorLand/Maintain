/**
 * # Template::EnvironmentLayerDescriptor::Source::Layers::EnvLandProductionBundled: one authored `.env.Land` layer row.
 *
 * @module Template/EnvironmentLayerDescriptor/Source/Layers/EnvLandProductionBundled
 */

pub const Const: Layer = Layer {
			File: r#".env.Land.Production.Bundled"#,

			Chunks: &[
				Chunk::Text(
					r#"# Sample: copy to `.env.Land.Production.Bundled` (gitignored) to override locally.
# ===========================================================================
# Land bundled-workbench env knobs - PRODUCTION OVERLAY.
#
# Sourced AFTER `.env.Land.Bundled.Sample` by `Maintain/Script/Tier
# Environment.sh` when `NODE_ENV=production`. Production builds always
# pack every workbench variant into one Vite/Astro-bundled tree so the
# shipped binary can switch between Electron / Browser / Sessions /
# Workbench layouts without re-bundling.
#
# Read by:
#   • Maintain/{Release,Debug}/Build.sh - sets `Pack` and `Boot` from
#     the selected --profile when this overlay is absent
#   • Element/Sky/astro.config.ts - drives Vite's rollupOptions.input
#   • Element/Sky/Source/pages/index.astro - renders the bundled Layout
#     for the active workbench when `Boot=true`
# ===========================================================================

# Pack every workbench variant. Production overrides the empty default
# in `.env.Land.Bundled.Sample` so a release build always has every
# layout available."#,
				),
				Chunk::Entry {
					Key: r#"Pack"#,

					Value: r#""electron browser sessions workbench""#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Render the bundled Layout for the active workbench at startup.
# Production overrides the dev default `Boot=false`."#,
				),
				Chunk::Entry { Key: r#"Boot"#, Value: r#"true"#, Active: true },
			],

			Sample: Sample::Same,
};

use super::super::super::Model::{Chunk, Layer, Sample};
