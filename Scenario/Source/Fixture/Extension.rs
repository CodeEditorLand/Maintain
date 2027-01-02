//! # Scenario::Fixture::Extension: real-extension snapshot and staged conformance extension
//!
//! ## Contract
//!
//! - `Snapshot(Source, Destination) -> Result<Snapshot_Guard, String>`: copies
//!   the real user extension directory (for example the installed Prettier
//!   extension) into a run-scoped snapshot root without modifying the source;
//!   the guard removes the snapshot root on drop.
//! - `Stage(Destination) -> Result<Staged, String>`: writes the run-scoped
//!   conformance test extension (`land-conformance-extension/package.json` and
//!   `out/extension.js`) into `Destination`; `Staged` removes the extension
//!   directory on drop.
//! - `Manifest_Text()` and `MODULE_TEXT`: the one Rust owner of the generated
//!   manifest and module text. The extension registers the
//!   `land.conformance.record` command, applies exactly one edit inserting
//!   `LAND_CONFORMANCE_EDIT`, shows one information toast
//!   `LAND_CONFORMANCE_TOAST` and starts one non-awaited modal warning
//!   `LAND_CONFORMANCE_DIALOG`; it calls no product effect-ledger API because
//!   effects come from the real Sky/Cocoon/Mountain owners.
//! - `MUST` keep the extension run-scoped: it is staged only into the Lodge
//!   snapshot root and never into product source or the user extension
//!   directory.
//!
//! ## Limits
//!
//! - The extension is a test fixture generated at run time, not a maintained
//!   `.js` source file in the repository.

/// Directory name of the staged conformance test extension.
pub const EXTENSION_DIRECTORY: &str = "land-conformance-extension";

/// Extension identifier of the staged conformance test extension.
pub const EXTENSION_ID: &str = "land.land-conformance-extension";

/// Command contributed by the staged conformance test extension.
pub const COMMAND_ID: &str = "land.conformance.record";

/// Edit marker inserted once by the conformance command.
pub const EDIT_MARKER: &str = "LAND_CONFORMANCE_EDIT";

/// Toast marker shown once by the conformance command.
pub const TOAST_MARKER: &str = "LAND_CONFORMANCE_TOAST";

/// Modal dialog marker shown once by the conformance command.
pub const DIALOG_MARKER: &str = "LAND_CONFORMANCE_DIALOG";

/// The generated `package.json` text of the conformance extension.
pub fn Manifest_Text() -> String {
	let Manifest = serde_json::json!({
		"activationEvents": [
			"onStartupFinished",
			"onCommand:land.conformance.record"
		],
		"contributes": {
			"commands": [
				{
					"command": "land.conformance.record",
					"title": "Land: Record Conformance"
				}
			]
		},
		"description": "Run-scoped conformance extension staged by Maintain Test --Scenario.",
		"displayName": "Land Conformance",
		"engines": {
			"vscode": "*"
		},
		"main": "./out/extension.js",
		"name": "land-conformance-extension",
		"publisher": "land",
		"version": "1.0.0"
	});

	let mut Text = serde_json::to_string_pretty(&Manifest)
		.unwrap_or_else(|_| String::from("{}"));

	Text.push('\n');

	Text
}

/// The generated `out/extension.js` text of the conformance extension.
pub const MODULE_TEXT: &str = r#"const vscode = require('vscode');

const EDIT_MARKER = 'LAND_CONFORMANCE_EDIT';
const TOAST_MARKER = 'LAND_CONFORMANCE_TOAST';
const DIALOG_MARKER = 'LAND_CONFORMANCE_DIALOG';

async function Record_Conformance() {
  const folder = vscode.workspace.workspaceFolders && vscode.workspace.workspaceFolders[0];
  const target = folder ? vscode.Uri.joinPath(folder.uri, 'src', 'app.js') : null;
  const document = target
    ? await vscode.workspace.openTextDocument(target)
    : await vscode.workspace.openTextDocument({ content: '' });
  const editor = await vscode.window.showTextDocument(document);
  await editor.edit((builder) => {
    builder.insert(new vscode.Position(0, 0), EDIT_MARKER + '\n');
  });
  vscode.window.showInformationMessage(TOAST_MARKER);
  void vscode.window.showWarningMessage(DIALOG_MARKER, { modal: true });
}

function activate(context) {
  context.subscriptions.push(
    vscode.commands.registerCommand('land.conformance.record', Record_Conformance),
  );
}

function deactivate() {}

module.exports = { activate, deactivate };
"#;

/// One run-scoped snapshot of the real extension directory.
pub struct Snapshot_Guard {
	Path: PathBuf,

	Disposed: bool,
}

impl Snapshot_Guard {
	/// The snapshot directory.
	pub fn Path(&self) -> &Path { &self.Path }

	/// Removes the snapshot directory once.
	pub fn Dispose(&mut self) {
		if self.Disposed {
			return;
		}

		self.Disposed = true;

		let _ = std::fs::remove_dir_all(&self.Path);
	}
}

impl Drop for Snapshot_Guard {
	fn drop(&mut self) { self.Dispose(); }
}

/// One staged conformance test extension.
pub struct Staged {
	Path: PathBuf,

	Disposed: bool,
}

impl Staged {
	/// The staged extension directory.
	pub fn Path(&self) -> &Path { &self.Path }

	/// Removes the staged extension directory once.
	pub fn Dispose(&mut self) {
		if self.Disposed {
			return;
		}

		self.Disposed = true;

		let _ = std::fs::remove_dir_all(&self.Path);
	}
}

impl Drop for Staged {
	fn drop(&mut self) { self.Dispose(); }
}

/// Copies the real extension directory into a run-scoped snapshot root.
pub fn Snapshot(
	Source: &Path,

	Destination: &Path,
) -> Result<Snapshot_Guard, String> {
	if !Source.is_dir() {
		return Err(format!(
			"extension source {} is not a directory",
			Source.display()
		));
	}

	let Source_Resolved = std::path::absolute(Source).map_err(|Error| {
		format!("extension source {}: {Error}", Source.display())
	})?;

	let Destination_Resolved =
		std::path::absolute(Destination).map_err(|Error| {
			format!("extension snapshot {}: {Error}", Destination.display())
		})?;

	if Source_Resolved == Destination_Resolved
		|| Destination_Resolved.starts_with(&Source_Resolved)
		|| Source_Resolved.starts_with(&Destination_Resolved)
	{
		return Err(format!(
			"extension snapshot {} must be outside the extension source {}",
			Destination.display(),
			Source.display()
		));
	}

	if Destination.exists() {
		std::fs::remove_dir_all(Destination).map_err(|Error| {
			format!(
				"reset extension snapshot {}: {Error}",
				Destination.display()
			)
		})?;
	}

	Hosted::File::Writes::Ensure::Fn(Destination)?;

	Copy_Directory(Source, Destination)?;

	Ok(Snapshot_Guard { Path: Destination.to_path_buf(), Disposed: false })
}

/// Writes the run-scoped conformance test extension into `Destination`.
pub fn Stage(Destination: &Path) -> Result<Staged, String> {
	let Directory = Destination.join(EXTENSION_DIRECTORY);

	if Directory.exists() {
		std::fs::remove_dir_all(&Directory).map_err(|Error| {
			format!("reset staged extension {}: {Error}", Directory.display())
		})?;
	}

	Hosted::File::Writes::Ensure::Fn(&Directory.join("out"))?;

	Hosted::File::Writes::Write::Fn(&Directory.join("package.json"), &Manifest_Text())?;

	Hosted::File::Writes::Write::Fn(
		&Directory.join("out").join("extension.js"),
		MODULE_TEXT,
	)?;

	Ok(Staged { Path: Directory, Disposed: false })
}

/// Copies one directory tree without modifying the source.
fn Copy_Directory(Source: &Path, Destination: &Path) -> Result<(), String> {
	let Entries = std::fs::read_dir(Source).map_err(|Error| {
		format!("read extension source {}: {Error}", Source.display())
	})?;

	for Entry in Entries {
		let Entry = Entry.map_err(|Error| {
			format!("read extension source {}: {Error}", Source.display())
		})?;

		let From = Entry.path();

		let To = Destination.join(Entry.file_name());

		if std::fs::metadata(&From)
			.map_err(|Error| {
				format!("stat extension entry {}: {Error}", From.display())
			})?
			.is_dir()
		{
			Hosted::File::Writes::Ensure::Fn(&To)?;

			Copy_Directory(&From, &To)?;
		} else {
			Hosted::File::Writes::Copy::Fn(&From, &To)?;
		}
	}

	Ok(())
}

use std::path::{Path, PathBuf};
