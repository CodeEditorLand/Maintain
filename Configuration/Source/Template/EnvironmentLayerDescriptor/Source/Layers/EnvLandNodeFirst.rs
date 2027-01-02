/**
 * # Template::EnvironmentLayerDescriptor::Source::Layers::EnvLandNodeFirst: one authored `.env.Land` layer row.
 *
 * @module Template/EnvironmentLayerDescriptor/Source/Layers/EnvLandNodeFirst
 */

pub const Const: Layer = Layer {
			File: r#".env.Land.NodeFirst"#,

			Chunks: &[
				Chunk::Text(
					r#"# Flavor overlay: Node - application tiers route to Cocoon (Node.js waterfall).
# Native host capabilities (environment paths, native dialogs, clipboard, window
# zoom/geometry, OS properties/color scheme) are implemented only by Mountain's
# Tauri webview; Cocoon is headless and answers null for them, so TierNativeHost
# stays Mountain. Wind also pins the nativeHost/window/dialog/nativeDialog
# prefixes to Mountain regardless of this value. Auth is served natively by
# Mountain's Authentication::ContractAuthentication (Cocoon has no auth route), so TierAuth
# stays Mountain."#,
				),
				Chunk::Entry {
					Key: r#"TierIPC"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTerminal"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierSCM"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierDebug"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierLanguageFeatures"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierSearch"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierOutputChannel"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierNativeHost"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTreeView"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierStorage"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierModel"#,

					Value: r#"Node"#,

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

					Value: r#"Node"#,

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
					r#"# Node: IN-TN-MM-NN-NN-NN (IPC Node, Tasks Node, Auth Mountain-native, rest Node)"#,
				),
				Chunk::Entry {
					Key: r#"ProductFlavor"#,

					Value: r#""INTNNNNNNN""#,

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
