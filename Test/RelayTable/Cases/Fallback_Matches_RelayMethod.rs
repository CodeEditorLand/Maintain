//! # Test::RelayTable::Cases::Fallback_Matches_RelayMethod: Fallback_Matches_RelayMethod

#[test]
fn Fn() {

	let RelayText = crate::Support::Read::Fn(
		&crate::Support::Root::Fn()
			.join("../Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts"),
	);

	let Table = Relay::Record::Table::Fn::Fn(
		&RelayText,

		"Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",
	)
	.expect("MainThreadProtocol.ts extracts");

	// Every mapped entry returns its wire with both surface spellings.
	for Each in &Table.Entry {
		let WithPrefix = format!("ExtHostRPC/{}", Each.Shape);

		assert_eq!(
			Relay::Check::Fallback::Fn(&Table, &WithPrefix, &Each.Method),

			Each.Wire,

			"Fallback({WithPrefix}, {}) did not return the mapped wire",

			Each.Method
		);

		assert_eq!(
			Relay::Check::Fallback::Fn(&Table, &Each.Shape, &Each.Method),

			Each.Wire,

			"Fallback({}, {}) did not return the mapped wire",

			Each.Shape,

			Each.Method
		);
	}

	// The cases Cocoon/Test/Relay.test.ts asserts, in the same order.
	let Cases:&[(&str, &str, &str)] = &[
		(
			"ExtHostRPC/MainThreadDiaglogsShape",

			"$showOpenDialog",

			"UserInterface.ShowOpenDialog",
		),

		(
			"ExtHostRPC/MainThreadDiaglogsShape",

			"$showSaveDialog",

			"UserInterface.ShowSaveDialog",
		),

		(
			"ExtHostRPC/MainThreadQuickOpenShape",

			"$showInputBox",

			"UserInterface.ShowInputBox",
		),

		(
			"ExtHostRPC/MainThreadCommandsShape",

			"$executeCommand",

			"executeCommand",
		),

		("ExtHostRPC/MainThreadWorkspaceShape", "$saveAll", "saveAll"),

		(
			"ExtHostRPC/MainThreadMessageServiceShape",

			"$showMessage",

			"showMessage",
		),

		(
			"ExtHostRPC/MainThreadTextEditorsShape",

			"$tryShowTextDocument",

			"showTextDocument",
		),

		(
			"ExtHostRPC/MainThreadWorkspaceShape",

			"$startFileSearch",

			"findFiles",
		),

		(
			"ExtHostRPC/MainThreadWorkspaceShape",

			"$startTextSearch",

			"findTextInFiles",
		),

		(
			"ExtHostRPC/MainThreadSCMShape",

			"$registerSourceControl",

			"$scm:registerSourceControl",
		),

		(
			"ExtHostRPC/MainThreadQuickDiffShape",

			"$registerQuickDiffProvider",

			"$scm:registerQuickDiffProvider",
		),

		(
			"ExtHostRPC/MainThreadTerminalServiceShape",

			"$createTerminal",

			"$terminal:create",
		),

		("ExtHostRPC/MainThreadTerminalServiceShape", "$show", "Terminal.Show"),

		(
			"ExtHostRPC/MainThreadTreeViewsShape",

			"$registerTreeViewDataProvider",

			"$tree:register",
		),

		("ExtHostRPC/MainThreadTreeViewsShape", "$reveal", "tree.reveal"),

		(
			"ExtHostRPC/MainThreadWebviewsShape",

			"$postMessage",

			"webview.postMessage",
		),

		(
			"ExtHostRPC/MainThreadWebviewViewsShape",

			"$registerWebviewViewProvider",

			"webview.registerView",
		),

		("ExtHostRPC/MainThreadStatusBarShape", "$setEntry", "$statusBar:set"),

		(
			"ExtHostRPC/MainThreadOutputServiceShape",

			"$register",

			"output.create",
		),

		("ExtHostRPC/MainThreadFileSystemShape", "$readFile", "fs.readFile"),

		("ExtHostRPC/MainThreadWorkspaceShape", "$save", "Workspace.Save"),

		(
			"ExtHostRPC/MainThreadConfigurationShape",

			"$updateConfigurationOption",

			"Configuration.Update",
		),

		(
			"ExtHostRPC/MainThreadQuickOpenShape",

			"$show",

			"MainThreadQuickOpenShape.show",
		),

		(
			"ExtHostRPC/MainThreadDiagnosticsShape",

			"$clear",

			"MainThreadDiagnosticsShape.clear",
		),

		("ExtHostRPC/MainThreadWindowShape", "plain", "plain"),
	];

	for (Surface, Method, Expected) in Cases {
		assert_eq!(
			Relay::Check::Fallback::Fn(&Table, Surface, Method),

			*Expected,
			"Fallback({Surface}, {Method}) did not match RelayMethod"
		);
	}

	// The two fallback sets the table was extracted beside.
	assert!(Table.SCMSurfaces.contains("MainThreadSCMShape"));

	assert!(Table.SCMSurfaces.contains("MainThreadQuickDiffShape"));

	assert_eq!(
		Table.SCMSurfaces.len(),

		2,

		"expected two SCM surfaces, read {:?}",

		Table.SCMSurfaces
	);

	let Ambiguous = [
		"show",

		"dispose",

		"reveal",

		"register",

		"close",

		"update",

		"clear",

		"refresh",

		"postMessage",

		"setHtml",

		"setOptions",

		"setTitle",

		"setMessage",

		"setBadge",
	];

	assert_eq!(
		Table.Ambiguous.len(),

		Ambiguous.len(),

		"expected {} ambiguous names, read {:?}",

		Ambiguous.len(),

		Table.Ambiguous
	);

	for Name in Ambiguous {
		assert!(
			Table.Ambiguous.contains(Name),

			"ambiguous name `{Name}` was not extracted"
		);
	}
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use LibraryMaintain::Derive::Relay;
