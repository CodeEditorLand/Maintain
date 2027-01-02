/**
 * # Template::EnvironmentLayerDescriptor::Source::Layers::EnvLandFull: one authored `.env.Land` layer row.
 *
 * @module Template/EnvironmentLayerDescriptor/Source/Layers/EnvLandFull
 */

pub const Const: Layer = Layer {
			File: r#".env.Land.Full"#,

			Chunks: &[
				Chunk::Text(
					r#"# ===========================================================================
# Flavor overlay: Full - Rust native where it exists, Mist WS, NodeDeferred IPC.
# The "ship it" flavor once Mist is stable. NodeDeferred at IPC layer so
# unknown commands still waterfall to Cocoon for standard VS Code execution.
# ===========================================================================
"#,
				),
				Chunk::Entry {
					Key: r#"TierIPC"#,

					Value: r#"NodeDeferred"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTerminal"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierSCM"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierDebug"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierLanguageFeatures"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierSearch"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierOutputChannel"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierNativeHost"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTreeView"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierStorage"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierModel"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTasks"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierAuth"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierEncryption"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierExtensionHost"#,

					Value: r#"Process"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierWebSocket"#,

					Value: r#"Mist"#,

					Active: true,
				},
				Chunk::Text(
					r#"# Full: ID-TN-MM-MM-MM-MM (IPC NodeDeferred, WS Mist, Tasks Node, Auth Mountain-native, rest Mtn)"#,
				),
				Chunk::Entry {
					Key: r#"ProductFlavor"#,

					Value: r#""IFTNMMMMMM""#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Shim tier - deep-hook VS Code engine interception (experimental).
# None (default, zero overhead) | Proxy (audit) | Replace (services) | Own (engine hooks) | Preempt (full control)"#,
				),
				Chunk::Entry {
					Key: r#"TierShim"#,

					Value: r#"None"#,

					Active: true,
				},
			],

			Sample: Sample::Absent,
};

use super::super::super::Model::{Chunk, Layer, Sample};
