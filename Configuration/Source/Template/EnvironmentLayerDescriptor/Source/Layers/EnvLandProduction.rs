/**
 * # Template::EnvironmentLayerDescriptor::Source::Layers::EnvLandProduction: one authored `.env.Land` layer row.
 *
 * @module Template/EnvironmentLayerDescriptor/Source/Layers/EnvLandProduction
 */

pub const Const: Layer = Layer {
			File: r#".env.Land.Production"#,

			Chunks: &[
				Chunk::Text(
					r#"# Sample: copy to `.env.Land.Production` (gitignored) to override locally.
# ===========================================================================
# Land tier-gating flags + product identity - PRODUCTION OVERLAY.
#
# `Maintain/Script/TierEnvironment.sh` sources `.env.Land.Production`
# AFTER `.env.Land` when the build is launched with `NODE_ENV=production`
# (or `Profile=*release*`). Every key here overrides the dev default in
# `.env.Land`. Keep this file in sync with `.env.Land` field-for-field;
# only the *values* should differ.
#
# Read by the same consumers as `.env.Land`:
#   • Mountain's build.rs (Rust feature activation + rustc-env exposure)
#   • Cocoon's Bootstrap (esbuild `define` substitution + process.env)
#   • Wind's vite.config.ts (import.meta.env resolution)
#   • Sky's astro.config.ts (runtime __LandTiers / __LandProduct injection,
#                            Sky/Public/product.json generation)
# ===========================================================================

# Product identity + version --------------------------------------------------
# `Quality=stable` flips Wind's productService into release-channel mode
# and gates the inline NLS source-map probe. `Commit` should be set by
# the release pipeline to the actual git SHA at tag time."#,
				),
				Chunk::Entry {
					Key: r#"ProductVersion"#,

					Value: r#""1.118.0""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductCommit"#,

					Value: r#""release""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductQuality"#,

					Value: r#""stable""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductNameShort"#,

					Value: r#""FIDDEE""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductNameLong"#,

					Value: r#""FIDDEE""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductApplicationName"#,

					Value: r#""fiddee""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductDataFolderName"#,

					Value: r#"".fiddee""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductURLProtocol"#,

					Value: r#""fiddee""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductServerApplicationName"#,

					Value: r#""fiddee-server""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductEmbedderIdentifier"#,

					Value: r#""fiddee-desktop""#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Network ports -------------------------------------------------------------
# Same defaults as dev; release builds inherit the user's machine. Override
# in `.env.Land.Local` for parallel installs."#,
				),
				Chunk::Entry {
					Key: r#"NetworkMountainPort"#,

					Value: r#"50051"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"NetworkCocoonPort"#,

					Value: r#"50052"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Transport + communication -------------------------------------------------"#,
				),
				Chunk::Entry {
					Key: r#"TierRemoteProcedureCall"#,

					Value: r#"gRPC"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierHTTPProxy"#,

					Value: r#"HandRolled"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierLogger"#,

					Value: r#"Standard"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierIPC"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# File system + search ------------------------------------------------------"#,
				),
				Chunk::Entry {
					Key: r#"TierFileSystem"#,

					Value: r#"Layer2"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierFindFiles"#,

					Value: r#"Layer3"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierGlob"#,

					Value: r#"JavaScript"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierFileWatcher"#,

					Value: r#"Layer4"#,

					Active: true,
				},
				Chunk::Text(
					r#"# Production ships assets Brotli-baked into the binary (smaller total on
# distribution; the extra build time is acceptable for a release build).
# Set to FileSystem to produce a disk-based production build instead."#,
				),
				Chunk::Entry {
					Key: r#"TierSchemeAssets"#,

					Value: r#"Embedded"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# VS Code API surface -------------------------------------------------------"#,
				),
				Chunk::Entry {
					Key: r#"TierConfiguration"#,

					Value: r#"Cache"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierDiagnostics"#,

					Value: r#"Full"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierClipboard"#,

					Value: r#"Layer3"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierOpenExternal"#,

					Value: r#"Layer3"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierDocumentMirror"#,

					Value: r#"Full"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Lifecycle + concurrency ---------------------------------------------------"#,
				),
				Chunk::Entry {
					Key: r#"TierExtensionActivation"#,

					Value: r#"Parallel8"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierExtensionScan"#,

					Value: r#"Sequential"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierModuleCache"#,

					Value: r#"Simple"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Telemetry -----------------------------------------------------------------
# Tier surface only - the actual on/off switch lives in
# `.env.Land.Production.Telemetry` (`Capture=false`)."#,
				),
				Chunk::Entry {
					Key: r#"TierTelemetry"#,

					Value: r#"Synchronous"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# VS Code surface tiers -----------------------------------------------------
# Mirror of the `.env.Land` "VS Code surface" block. Production keeps the
# Mountain-native routing for every domain; flip individual entries to
# `Node` / `NodeDeferred` to fall back to the Cocoon path for a release-
# specific A/B comparison. Per the file-header invariant these tiers must
# appear field-for-field in this file too so production overrides are
# discoverable from the env-file surface (a fall-through to the build.rs
# default works but leaves the override invisible to operators)."#,
				),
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
# Command-event broadcast tier ----------------------------------------------
# `On` would dual-emit `$acceptCommandExecuted` to Cocoon for every
# extension-host-originated `vscode.commands.executeCommand` call so
# peer extensions can observe the event. Default `Off` - the extra Vine
# notification roundtrip per executeCommand has a measurable latency
# cost; flip to `On` only when an installed peer extension needs the
# event."#,
				),
				Chunk::Entry {
					Key: r#"TierCommandEventBroadcast"#,

					Value: r#"Off"#,

					Active: true,
				},
				Chunk::Text(r#""#),
				Chunk::Entry {
					Key: r#"Disable"#,

					Value: r#"false"#,

					Active: true,
				},
			],

			Sample: Sample::Same,
};

use super::super::super::Model::{Chunk, Layer, Sample};
