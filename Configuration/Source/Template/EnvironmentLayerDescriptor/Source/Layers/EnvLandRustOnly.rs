/**
 * # Template::EnvironmentLayerDescriptor::Source::Layers::EnvLandRustOnly: one authored `.env.Land` layer row.
 *
 * @module Template/EnvironmentLayerDescriptor/Source/Layers/EnvLandRustOnly
 */

pub const Const: Layer = Layer {
			File: r#".env.Land.RustOnly"#,

			Chunks: &[
				Chunk::Text(
					r#"# Flavor overlay: RustOnly - all tiers Mountain (Rust-native, no Node fallback)"#,
				),
				Chunk::Entry {
					Key: r#"TierIPC"#,

					Value: r#"Mountain"#,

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

					Value: r#"Mountain"#,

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

					Value: r#"Disabled"#,

					Active: true,
				},
				Chunk::Text(
					r#"# RustOnly: IW-TM-AM-MM-MM-MM (IPC Mtn, Tasks Mtn, Auth Mtn, all Mtn)"#,
				),
				Chunk::Entry {
					Key: r#"ProductFlavor"#,

					Value: r#""IWTAMMMMMM""#,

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
