//! # Manual::Render::ExtensionHost_Behavior: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::ExtensionHost_Behavior` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(ExtensionHost: &str) -> String {
	match ExtensionHost {
		"CocoonNode" => {
			String::from("Extensions run in the Node.js Cocoon extension host.")
		},

		"CocoonInProcess" => {
			String::from("Extensions run in the in-process Cocoon host.")
		},

		"ServerNode" => {
			String::from("Extensions run in the server-side Node host.")
		},

		"WebWorker" => String::from("Extensions run in a Web Worker host."),

		"GroveWASM" => {
			String::from(
				"Grove WASM extension host is launched via the ExtensionHostGrove feature.",
			)
		},

		"None" => String::from("No extension host is started."),

		_ => format!("The extension host is `{ExtensionHost}`."),
	}
}
