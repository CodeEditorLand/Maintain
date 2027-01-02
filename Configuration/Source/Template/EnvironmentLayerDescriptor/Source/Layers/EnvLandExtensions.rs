/**
 * # Template::EnvironmentLayerDescriptor::Source::Layers::EnvLandExtensions: one authored `.env.Land` layer row.
 *
 * @module Template/EnvironmentLayerDescriptor/Source/Layers/EnvLandExtensions
 */

pub const Const: Layer = Layer {
			File: r#".env.Land.Extensions"#,

			Chunks: &[
				Chunk::Text(
					r#"# ===========================================================================
# Land extension directory configuration. Read by:
#   • Mountain's ScanPathConfigure (directory enumeration)
#   • Mountain's VsixInstaller (install destination root)
#   • Mountain's extension scanner (user vs system classification)
#
# Copy this file to `.env.Land.Extensions` (gitignored) to override the
# default directory layout. Naming convention: every Land env var is a
# single-word, action-oriented, PascalCase verb.
# ===========================================================================

# Built-in extension source (read-only, ships with Land) --------------------
# Relative to the Tauri bundle's Resources directory in production, or
# Element/Sky/Target/Static/Application/extensions in development."#,
				),
				Chunk::Entry { Key: r#"Ship"#, Value: r#""#, Active: false },
				Chunk::Text(
					r#"
# User extension install root ----------------------------------------------
# Where `InstallVsix` writes and where scanner enumerates user extensions.
# Default: $HOME/.land/extensions (or %APPDATA%\Land\extensions on Windows).
# VS Code equivalent: ~/.vscode/extensions."#,
				),
				Chunk::Entry { Key: r#"Lodge"#, Value: r#""#, Active: false },
				Chunk::Text(
					r#"
# Additional extension paths (colon-separated, macOS/Linux; semicolon
# on Windows). Scanned in order; duplicates by publisher.name are
# ignored. Matches VS Code's `--extensions-dir=<dir1>:<dir2>` CLI flag."#,
				),
				Chunk::Entry { Key: r#"Extend"#, Value: r#""#, Active: false },
				Chunk::Text(
					r#"
# Development extensions root. Repo-local extensions under active
# development. Matches VS Code's `--extensionDevelopmentPath=<dir>`.
# Extensions here always load regardless of enablement state."#,
				),
				Chunk::Entry { Key: r#"Probe"#, Value: r#""#, Active: false },
				Chunk::Text(
					r#"
# Skip built-in extensions (`--disable-extensions` + built-in exclusion).
# When true, only user + dev extensions load."#,
				),
				Chunk::Entry {
					Key: r#"Skip"#,

					Value: r#"false"#,

					Active: false,
				},
				Chunk::Text(
					r#"
# Mute all extensions (built-in, user, and dev)."#,
				),
				Chunk::Entry {
					Key: r#"Mute"#,

					Value: r#"false"#,

					Active: false,
				},
				Chunk::Text(
					r#"
# Auto-install built-in extensions (run `npm install --production` in each)."#,
				),
				Chunk::Entry {
					Key: r#"Wire"#,

					Value: r#"true"#,

					Active: false,
				},
				Chunk::Text(
					r#"
# Auto-install runtime dependencies for user-installed extensions."#,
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
