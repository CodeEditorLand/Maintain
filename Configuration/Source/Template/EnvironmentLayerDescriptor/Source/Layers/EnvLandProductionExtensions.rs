/**
 * # Template::EnvironmentLayerDescriptor::Source::Layers::EnvLandProductionExtensions: one authored `.env.Land` layer row.
 *
 * @module Template/EnvironmentLayerDescriptor/Source/Layers/EnvLandProductionExtensions
 */

pub const Const: Layer = Layer {
			File: r#".env.Land.Production.Extensions"#,

			Chunks: &[
				Chunk::Text(
					r#"# Sample: copy to `.env.Land.Production.Extensions` (gitignored) to override locally.
# ===========================================================================
# Land extension directory configuration - PRODUCTION OVERLAY.
#
# Sourced AFTER `.env.Land.Extensions` by `Maintain/Script/Tier
# Environment.sh` when `NODE_ENV=production`. Production binaries ship
# their built-in extensions inside the Tauri bundle's `Resources/`
# directory; user extensions land in `$HOME/.fiddee/extensions` and are
# scanned alongside the built-ins on every boot.
#
# Read by:
#   • Mountain's ScanPathConfigure (directory enumeration)
#   • Mountain's VsixInstaller (install destination root)
#   • Mountain's extension scanner (user vs system classification)
# ===========================================================================

# Built-in extension source. Empty value lets Mountain auto-resolve to
# the bundle's `Resources/extensions` directory at runtime - the
# correct path differs between `.app`, `.dmg`, `.deb`, `.rpm`, `.msi`
# layouts so a hard-coded value here would break one of them."#,
				),
				Chunk::Entry { Key: r#"Ship"#, Value: r#""#, Active: false },
				Chunk::Text(
					r#"
# User extension install root. Empty = OS default
# (`$HOME/.fiddee/extensions` on Unix, `%APPDATA%\.fiddee\extensions` on
# Windows). Override only when shipping a portable layout."#,
				),
				Chunk::Entry { Key: r#"Lodge"#, Value: r#""#, Active: false },
				Chunk::Text(
					r#"
# Additional extension paths - empty in production. Power users set
# this via the `--extensions-dir=<dir1>:<dir2>` CLI flag at launch."#,
				),
				Chunk::Entry { Key: r#"Extend"#, Value: r#""#, Active: false },
				Chunk::Text(
					r#"
# Development extensions root - never set in production releases."#,
				),
				Chunk::Entry { Key: r#"Probe"#, Value: r#""#, Active: false },
				Chunk::Text(
					r#"
# Skip built-in extensions - OFF in production. The bundled built-ins
# are the curated set we ship; disabling them produces a near-empty
# editor."#,
				),
				Chunk::Entry {
					Key: r#"Skip"#,

					Value: r#"false"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Mute every extension - OFF in production. Used only for the dev-mode
# kernel-debugging build."#,
				),
				Chunk::Entry {
					Key: r#"Mute"#,

					Value: r#"false"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Auto-install built-in extensions' runtime dependencies. OFF in
# production - built-ins are pre-bundled with their `node_modules` at
# build time (the Sky build pipeline runs `npm install --production`
# during `astro build` and freezes the result into the resource tree).
# Re-running the install at boot would just be wasted I/O."#,
				),
				Chunk::Entry {
					Key: r#"Wire"#,

					Value: r#"false"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Auto-install user-extension runtime dependencies. ON in production -
# user extensions arrive via `.vsix` / direct copy and may not have
# their `node_modules` populated yet."#,
				),
				Chunk::Entry {
					Key: r#"Install"#,

					Value: r#"true"#,

					Active: true,
				},
			],

			Sample: Sample::Same,
};

use super::super::super::Model::{Chunk, Layer, Sample};
