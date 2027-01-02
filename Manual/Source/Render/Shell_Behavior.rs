//! # Manual::Render::Shell_Behavior: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Shell_Behavior` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Shell: &str) -> String {
	match Shell {
		"Tauri" => {
			String::from(
				"The app runs inside the native Tauri shell. Mountain supplies the native backend and the WebView loads the workbench.",
			)
		},

		"Browser" => {
			String::from(
				"The app runs in a browser. There is no Tauri native window; the workbench is served from the Rest/Sky output.",
			)
		},

		"Node" => {
			String::from(
				"The app runs as a Node process. It can serve the workbench over HTTP and/or host the extension host without a desktop window.",
			)
		},

		"Electron" => {
			String::from(
				"The `Electron` shell label is a legacy Electron-compat label on a Tauri-built Mountain package: Wind installs Electron globals over Tauri, Rest polyfills `ipcRenderer`/`process`, and Sky's Electron layout uses Tauri events. No Electron runtime is launched, Mountain opens no window for `Shell=Electron` (`Route::Branch::Predicate::Opens_Window` is false; the runtime path is `electron-service`), and Wind/Sky construct no `ElectronIPC` renderer transport. The profile builds and packages, but it is unsupported at runtime.",
			)
		},

		_ => format!("The shell is `{Shell}`."),
	}
}
