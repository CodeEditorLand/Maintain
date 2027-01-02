//! # Manual::Render::Transport_Behavior: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Transport_Behavior` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Transport: &str) -> String {
	match Transport {
		"TauriIPC" => {
			String::from("Renderer-to-backend traffic uses Tauri IPC.")
		},

		"TauriChannel" => {
			String::from("Renderer-to-backend traffic uses Tauri channels.")
		},

		"ElectronIPC" => {
			String::from("Renderer-to-backend traffic uses Electron IPC.")
		},

		"VinegRPC" => {
			String::from("Renderer-to-backend traffic uses Vine gRPC.")
		},

		"VinegRPCWeb" => {
			String::from("Renderer-to-backend traffic uses Vine gRPC-Web.")
		},

		"WebSocketDirect" => {
			String::from("Renderer-to-backend traffic uses a direct WebSocket.")
		},

		"ServerWS" => {
			String::from(
				"Renderer-to-backend traffic uses the server WebSocket.",
			)
		},

		_ => format!("The transport is `{Transport}`."),
	}
}
