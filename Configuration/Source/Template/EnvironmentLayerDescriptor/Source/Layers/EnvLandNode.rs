/**
 * # Template::EnvironmentLayerDescriptor::Source::Layers::EnvLandNode: one authored `.env.Land` layer row.
 *
 * @module Template/EnvironmentLayerDescriptor/Source/Layers/EnvLandNode
 */

pub const Const: Layer = Layer {
			File: r#".env.Land.Node"#,

			Chunks: &[
				Chunk::Text(
					r#"# ===========================================================================
# Land Node.js runtime configuration. Read by:
#   • Mountain's NodeResolver (Cocoon sidecar spawn)
#   • Mountain's CocoonManagement (env forwarding to the spawned node)
#
# Copy this file to `.env.Land.Node` (gitignored) to pin a specific Node
# binary or override the shipped Node lookup. Naming convention: every
# Land env var is a single-word, action-oriented, PascalCase verb.
# ===========================================================================

# Explicit Node binary override ---------------------------------------------
# Absolute path to a `node` binary. If set and the file exists, Mountain
# uses it unconditionally and skips the version-manager / PATH chain.
# Leave unset to enable automatic resolution.
#
# Example:
#   Pick=/opt/homebrew/opt/node@24/bin/node
#   Pick=~/.nvm/versions/node/v24.15.0/bin/node"#,
				),
				Chunk::Entry { Key: r#"Pick"#, Value: r#""#, Active: false },
				Chunk::Text(
					r#"
# Minimum Node major version required by Cocoon -----------------------------
# Cocoon's bundled extension host needs Node >= 20 for the stable
# AbortSignal and structuredClone surface. If resolved node reports
# lower, Mountain logs a warning but still spawns (VS Code extensions
# mostly still work)."#,
				),
				Chunk::Entry {
					Key: r#"Require"#,

					Value: r#"20"#,

					Active: true,
				},
			],

			Sample: Sample::Same,
};

use super::super::super::Model::{Chunk, Layer, Sample};
