/**
 * # Template::EnvironmentLayerDescriptor::Source::Layers::EnvLandProductionTelemetry: one authored `.env.Land` layer row.
 *
 * @module Template/EnvironmentLayerDescriptor/Source/Layers/EnvLandProductionTelemetry
 */

pub const Const: Layer = Layer {
			File: r#".env.Land.Production.Telemetry"#,

			Chunks: &[
				Chunk::Text(
					r#"# Sample: copy to `.env.Land.Production.Telemetry` (gitignored) to override locally.
# ===========================================================================
# Land OTLP telemetry configuration - PRODUCTION OVERLAY.
#
# Sourced AFTER `.env.Land.Telemetry` by `Maintain/Script/TierEnvironment.sh`
# when `NODE_ENV=production`. PRODUCTION SHIPS WITH ZERO TELEMETRY.
#
# The release build's tree-shake gates (every Rust call gated on
# `cfg!(debug_assertions)`, every TS call gated on `import.meta.env.DEV` /
# `NODE_ENV !== "production"`) already drop every emit path. THIS FILE IS
# BELT-AND-BRACES: `Capture=false` and `Emit=false` short-circuit any path
# the tree-shake might have missed.
# ===========================================================================

# OTLP collector endpoint. Defaulted to localhost for local diagnosis."#,
				),
				Chunk::Entry {
					Key: r#"Pipe"#,

					Value: Common::Telemetry::Configuration::Defaults::Default_Pipe::Const,

					Active: true,
				},
				Chunk::Text(
					r#"
# OTLP exporter. OFF in production."#,
				),
				Chunk::Entry {
					Key: r#"Emit"#,

					Value: r#"false"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Master telemetry kill switch - the most important line in this file."#,
				),
				Chunk::Entry {
					Key: r#"Capture"#,

					Value: r#"false"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Span filter. Empty / unset disables every span emit."#,
				),
				Chunk::Entry { Key: r#"Trace"#, Value: r#""#, Active: true },
				Chunk::Text(
					r#"
# Persist outgoing payloads to per-session NDJSON - OFF in production."#,
				),
				Chunk::Entry { Key: r#"Record"#, Value: r#"0"#, Active: true },
			],

			Sample: Sample::Same,
};

use super::super::super::Model::{Chunk, Layer, Sample};
