/**
 * # Template::EnvironmentLayerDescriptor::Source::Layers::EnvLandShim: one authored `.env.Land` layer row.
 *
 * @module Template/EnvironmentLayerDescriptor/Source/Layers/EnvLandShim
 */

pub const Const: Layer = Layer {
			File: r#".env.Land.Shim"#,

			Chunks: &[
				Chunk::Text(
					r#"# Sample: copy to `.env.Land.Shim` (gitignored) to override locally.
# ===========================================================================
# Flavor overlay: Shim (experimental) - deep-hook intercept + selective swallow.
# Sources on top of .env.Land to activate the VS Code engine shim at the
# Proxy level (audit only, no behavioral change).
#
# To activate:
#   export TierShim=Proxy
#   sh Maintain/Debug/Build.sh --profile debug-electron-bundled
#
# Or source this file before the build:
#   set -a; . .env.Land.Shim; set +a
#   sh Maintain/Debug/Build.sh --profile debug-electron-bundled
#
# ===========================================================================

# ═════════════════════════════════════════════════════════════════════════════
# SHIM ACTIVATION LEVEL
# ═════════════════════════════════════════════════════════════════════════════
# Start with Proxy (audit-only - logs every service resolution to dev stream,
# zero behavioral change). Once audit confirms safe domains, bump to Replace
# to swap individual services with Land shims.
#
#   None      - Off (default)
#   Proxy     - Audit only (safe default for experimentation)
#   Replace   - Replace services with Land shims
#   Own       - Land owns the InstantiationService
#   Preempt   - Land controls BrowserMain.open()"#,
				),
				Chunk::Entry {
					Key: r#"TierShim"#,

					Value: r#"None"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# ═════════════════════════════════════════════════════════════════════════════
# TIER OVERRIDES (same as .env.Land defaults - no change)
# ═════════════════════════════════════════════════════════════════════════════"#,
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

					Value: r#"Disabled"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Shim: IW-TN-AN-MM-MM-MM-S (same as default but with Shim marker)"#,
				),
				Chunk::Entry {
					Key: r#"ProductFlavor"#,

					Value: r#""IWTNMMMMMM""#,

					Active: true,
				},
			],

			Sample: Sample::Own(&[
				Chunk::Text(
					r#"# Sample: copy to `.env.Land.Shim` (gitignored) to override locally.
# ===========================================================================
# Flavor overlay: Shim (experimental) - deep-hook intercept + selective swallow.
# Sources on top of .env.Land to activate the VS Code engine shim at the
# Proxy level (audit only, no behavioral change).
#
# To activate:
#   export TierShim=Proxy
#   sh Maintain/Debug/Build.sh --profile debug-electron-bundled
#
# Or source this file before the build:
#   set -a; . .env.Land.Shim; set +a
#   sh Maintain/Debug/Build.sh --profile debug-electron-bundled
#
# ===========================================================================

# ═════════════════════════════════════════════════════════════════════════════
# SHIM ACTIVATION LEVEL
# ═════════════════════════════════════════════════════════════════════════════
# Default is None (shim off). Set Proxy (audit-only - logs every service
# resolution to dev stream, zero behavioral change) to experiment. Once audit
# confirms safe domains, bump to Replace to swap individual services.
#
#   None      - Off (default)
#   Proxy     - Audit only (safe default for experimentation)
#   Replace   - Replace services with Land shims
#   Own       - Land owns the InstantiationService
#   Preempt   - Land controls BrowserMain.open()"#,
				),
				Chunk::Entry {
					Key: r#"TierShim"#,
					Value: r#"None"#,
					Active: true,
				},
				Chunk::Text(
					r#"
# ═════════════════════════════════════════════════════════════════════════════
# TIER OVERRIDES (same as .env.Land defaults - no change)
# ═════════════════════════════════════════════════════════════════════════════"#,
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
					Value: r#"Disabled"#,
					Active: true,
				},
				Chunk::Text(
					r#"
# Shim: IW-TN-AN-MM-MM-MM (same as default when the shim is off)"#,
				),
				Chunk::Entry {
					Key: r#"ProductFlavor"#,
					Value: r#""IWTNMMMMMM""#,
					Active: true,
				},
			]),
};

use super::super::super::Model::{Chunk, Layer, Sample};
