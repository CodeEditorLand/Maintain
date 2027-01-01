//! # FeatureConformance::Flavor: classify one profile into its build flavor
//!
//! ## Contract
//!
//! - `Classify(Shell, Workbench, ExtensionHost) -> Result<Flavor, String>`: the
//!   one deterministic mapping from a resolved profile's shell, workbench and
//!   extension host to the eight conformance flavors.
//!   - `Workbench == "None"` -> `Headless` (no workbench renderer; the Node
//!     headless server profiles included).
//!   - `Electron` shell -> `Electron` (the legacy Electron-compat shim flavor
//!     on Tauri: a Tauri-built Mountain package whose Electron-shaped shims run
//!     on Tauri events; no Electron runtime is used).
//!   - `Node` shell -> `RestNode` (Rest server tree, no Tauri binary).
//!   - `Browser` shell -> `RestBrowser` (Rest browser tree, any extension host:
//!     server, worker or Grove WASM).
//!   - `Tauri` shell:
//!     - `GroveWASM` or `WebWorker` extension host -> `GroveWASMWorker` (Grove
//!       WASM and Web Worker profiles share the no-Cocoon worker shape).
//!     - `ExtensionHost == "None"` -> `Minimal` (no extension host).
//!     - `Workbench == "Embedded"` -> `Embedded`.
//!     - otherwise -> `Tauri` (Tauri-hosted workbench with Cocoon or the
//!       server-side extension host; includes Remote/Server workbenches).
//! - Unknown shells or extension hosts return a message instead of silently
//!   falling into `Tauri`.
//!
//! ## Limits
//!
//! - Pure over the three descriptor fields; no file reads. The flavor is a
//!   classification of the build shape, not a new registry of profiles.

use super::Model::Flavor;

/// Classify one resolved profile into its build flavor.
///
/// # Errors
///
/// Returns a message when the shell or extension host is unknown.
pub fn Classify(
	Shell: &str,

	Workbench: &str,

	ExtensionHost: &str,
) -> Result<Flavor, String> {
	if Workbench == "None" {
		return Ok(Flavor::Headless);
	}

	match Shell {
		// Legacy Electron-compat shim label on Tauri, not a live Electron
		// runtime.
		"Electron" => Ok(Flavor::Electron),

		"Node" => Ok(Flavor::RestNode),

		"Browser" => Ok(Flavor::RestBrowser),

		"Tauri" => {
			match ExtensionHost {
				"GroveWASM" | "WebWorker" => Ok(Flavor::GroveWASMWorker),

				"None" => Ok(Flavor::Minimal),

				"CocoonNode" | "ServerNode" => {
					if Workbench == "Embedded" {
						return Ok(Flavor::Embedded);
					}

					Ok(Flavor::Tauri)
				},

				Other => {
					Err(format!(
						"unknown extension host `{Other}` for Tauri profile"
					))
				},
			}
		},

		Other => Err(format!("unknown shell `{Other}`")),
	}
}

/// Validate a flavor label from the FeatureCore registry or baseline.
///
/// # Errors
///
/// Returns a message naming the unknown label.
pub fn Parse(Label: &str) -> Result<Flavor, String> {
	Flavor::Parse(Label)
		.ok_or_else(|| format!("unknown conformance flavor `{Label}`"))
}
