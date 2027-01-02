/**
 * # Template::EnvironmentLayerDescriptor::Source::Layers::EnvLandTelemetry: one authored `.env.Land` layer row.
 *
 * @module Template/EnvironmentLayerDescriptor/Source/Layers/EnvLandTelemetry
 */

pub const Const: Layer = Layer {
			File: r#".env.Land.Telemetry"#,

			Chunks: &[
				Chunk::Text(
					r#"# ===========================================================================
# Land OTLP telemetry configuration - sample overlay.
#   • Mountain's Binary/Build/Telemetry constants (Rust backend)
#   • Cocoon's Telemetry/OTLPBridge (Node)
#   • Wind / Sky / Worker bridges (browser + service worker)
#   • Console::Telemetry (Rust sidecars)
#
# Development opt-in only. Copy this file to `.env.Land.Telemetry` (gitignored)
# to override locally.
# ===========================================================================

# OTLP HTTP collector endpoint. Bound to localhost by Compose.yaml."#,
				),
				Chunk::Entry {
					Key: r#"Pipe"#,

					Value: Common::Telemetry::Configuration::Defaults::Default_Pipe::Const,

					Active: true,
				},
				Chunk::Text(
					r#"
# Independent toggle for the OTLP exporter side."#,
				),
				Chunk::Entry {
					Key: r#"Emit"#,

					Value: r#"false"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Master telemetry kill switch. `Capture=false` stops OTLP everywhere."#,
				),
				Chunk::Entry {
					Key: r#"Capture"#,

					Value: r#"false"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Span / element filter (RUST_LOG-like). Leave empty to let Diagnostics pick."#,
				),
				Chunk::Entry { Key: r#"Trace"#, Value: r#""#, Active: true },
				Chunk::Text(
					r#"
# Mirror outgoing payloads to a per-session NDJSON log. Enable with `Record=1`."#,
				),
				Chunk::Entry { Key: r#"Record"#, Value: r#"0"#, Active: true },
			],

			Sample: Sample::Own(&[
				Chunk::Text(
					r#"# ===========================================================================
# Land OTLP telemetry configuration - sample overlay.
#   • Mountain's Binary/Build/Telemetry constants (Rust backend)
#   • Cocoon's Telemetry/OTLPBridge (Node)
#   • Wind / Sky / Worker bridges (browser + service worker)
#   • Console::Telemetry (Rust sidecars)
#
# Safe default: telemetry is off until explicitly enabled. Copy this file to
# `.env.Land.Telemetry` (gitignored) to override locally.
# ===========================================================================

# OTLP HTTP collector endpoint. Bound to localhost by Compose.yaml."#,
				),
				Chunk::Entry {
					Key: r#"Pipe"#,
					Value: Common::Telemetry::Configuration::Defaults::Default_Pipe::Const,
					Active: true,
				},
				Chunk::Text(
					r#"
# Independent toggle for the OTLP exporter side."#,
				),
				Chunk::Entry {
					Key: r#"Emit"#,
					Value: r#"false"#,
					Active: true,
				},
				Chunk::Text(
					r#"
# Master telemetry kill switch. `Capture=false` stops OTLP everywhere."#,
				),
				Chunk::Entry {
					Key: r#"Capture"#,
					Value: r#"false"#,
					Active: true,
				},
				Chunk::Text(
					r#"
# Span / element filter (RUST_LOG-like). Leave empty to let Diagnostics pick."#,
				),
				Chunk::Entry { Key: r#"Trace"#, Value: r#""#, Active: true },
				Chunk::Text(
					r#"
# Mirror outgoing payloads to a per-session NDJSON log. Enable with `Record=1`."#,
				),
				Chunk::Entry { Key: r#"Record"#, Value: r#"0"#, Active: true },
			]),
};

use super::super::super::Model::{Chunk, Layer, Sample};
