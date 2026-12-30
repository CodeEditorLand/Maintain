//! # Codegen::Generator::Reverse::RenderAdapters: render the typed reverse route adapters
//!
//! ## Contract
//!
//! - `Fn(Rows:&[Route]) -> Type<String>`: render the typed `ReverseAdapters`
//!   projection from the derived route rows and the Rest protocol parameter
//!   names (`Row.Parameters`), for the pass-through routes whose handlers have
//!   no provider-specific behaviour.
//! - `MUST` read parameter names from `Derive::Reverse` rows, never from a
//!   second hand-maintained table.
//! - The shared write stage gates the emitted `.ts` once at its real path; this
//!   renderer does not type-check.
//!
//! ## Limits
//!
//! - `Adapter_Entries` is the migration list: a key is added here only after
//!   its hand handler has been deleted and the generated adapter reproduces its
//!   decoding (`Arguments` positional/named binding, `Single` whole-payload DTO
//!   fallback, or `Codec` DTO codec names) and cancellation-token stub.
//! - Dynamic shape/proxy union rows have no single protocol signature and are
//!   not emitted.

/// The pass-through route keys and decoding modes served by generated adapters.
pub(crate) const Adapter_Entries:[(&str, &str); 51] = [
	("$findExecutable", "Arguments"),
	("$jsonTasksSupported", "Arguments"),
	("ExtHostTask$findExecutable", "Arguments"),
	("ExtHostTask$jsonTasksSupported", "Arguments"),
	("ExtHostTaskService$findExecutable", "Arguments"),
	("ExtHostTaskService$jsonTasksSupported", "Arguments"),
	("$waitForInitialCollectionProviders", "Arguments"),
	("ExtHostMcp$waitForInitialCollectionProviders", "Arguments"),
	("$onDidChangeWorkspaceTrustedFolders", "Arguments"),
	("$onDidGrantWorkspaceTrust", "Arguments"),
	("ExtHostWorkspace$onDidChangeWorkspaceTrustedFolders", "Arguments"),
	("ExtHostWorkspace$onDidGrantWorkspaceTrust", "Arguments"),
	("$onDidLockScreen", "Arguments"),
	("$onDidResume", "Arguments"),
	("$onDidSuspend", "Arguments"),
	("$onDidUnlockScreen", "Arguments"),
	("$onWillShutdown", "Arguments"),
	("ExtHostPower$onDidLockScreen", "Arguments"),
	("ExtHostPower$onDidResume", "Arguments"),
	("ExtHostPower$onDidSuspend", "Arguments"),
	("ExtHostPower$onDidUnlockScreen", "Arguments"),
	("ExtHostPower$onWillShutdown", "Arguments"),
	("test.syncTests", "Arguments"),
	("$extensionTestsExecute", "Arguments"),
	("ExtHostChatProvider$onChatModelsChange", "Arguments"),
	("$resolveMcpLaunch", "Arguments"),
	("ExtHostMcp$resolveMcpLaunch", "Arguments"),
	("$sendMessage", "Arguments"),
	("ExtHostMcp$sendMessage", "Arguments"),
	("$stopMcp", "Arguments"),
	("ExtHostMcp$stopMcp", "Arguments"),
	("ExtHostChatSkills$invokeTool", "Single"),
	("ExtHostLanguageModelTools$invokeTool", "Single"),
	("$onDidEndTaskProblemMatchers", "Single"),
	("$onDidStartTaskProblemMatchers", "Single"),
	("ExtHostTask$onDidEndTaskProblemMatchers", "Single"),
	("ExtHostTask$onDidStartTaskProblemMatchers", "Single"),
	("ExtHostTaskService$onDidEndTaskProblemMatchers", "Single"),
	("ExtHostTaskService$onDidStartTaskProblemMatchers", "Single"),
	("scm.provideHistoryItemChanges", "Codec"),
	("ExtHostSCM$provideHistoryItemChanges", "Codec"),
	("scm.provideHistoryItemRefs", "Codec"),
	("ExtHostSCM$provideHistoryItemRefs", "Codec"),
	("scm.resolveHistoryItem", "Codec"),
	("ExtHostSCM$resolveHistoryItem", "Codec"),
	("scm.resolveHistoryItemChatContext", "Codec"),
	("ExtHostSCM$resolveHistoryItemChatContext", "Codec"),
	("scm.resolveHistoryItemChangeRangeChatContext", "Codec"),
	("ExtHostSCM$resolveHistoryItemChangeRangeChatContext", "Codec"),
	("scm.resolveHistoryItemRefsCommonAncestor", "Codec"),
	("ExtHostSCM$resolveHistoryItemRefsCommonAncestor", "Codec"),
];

/// Render the typed reverse route adapter projection.
///
/// Never fails; the caller's write stage gates the emitted TypeScript.
pub fn Fn(Rows:&[Route]) -> Type<String> {
	let mut Out = String::new();

	Out.push_str("// Source: the derived reverse route rows\n");

	Out.push_str("// and the Rest protocol method signatures.\n");

	Out.push_str(
		"// Do not edit by hand; edit the Reverse generator and run `Maintain Codegen Reverse`.\n\n",
	);

	Out.push_str("export interface ReverseAdapterRow {\n");

	Out.push_str("\treadonly Key: string;\n\n");

	Out.push_str("\treadonly Kind: \"Notification\" | \"Request\";\n\n");

	Out.push_str("\treadonly Shape: string;\n\n");

	Out.push_str("\treadonly Proxy: string;\n\n");

	Out.push_str("\treadonly Parameters: readonly string[];\n");

	Out.push_str("\n\treadonly Codecs: readonly string[];\n");

	Out.push_str(
		"\n\treadonly Mode: \"Arguments\" | \"Single\" | \"Codec\";\n",
	);

	Out.push_str("}\n\n");

	Out.push_str(
		"export const ReverseAdapters: readonly ReverseAdapterRow[] = [\n",
	);

	// Every adapter row block is independent; render the blocks concurrently on
	// the shared Maintain pool and append in route order so the output bytes
	// equal a sequential pass.
	let Blocks:Vec<String> =
		::Runtime::Pool::Ordered::Fn::Fn(Rows, |Row| {
			Ok::<_, ::Generator::Runtime::Error::Enum>(Adapter_Block(Row))
		})
		.unwrap_or_else(|_| Rows.iter().map(|Row| Adapter_Block(Row)).collect());

	for Block in Blocks {
		Out.push_str(&Block);
	}

	Out.push_str("] as const;\n");

	Ok(Out)
}

/// Render one adapter row block; empty when the route has no adapter entry.
fn Adapter_Block(Row:&Route) -> String {
	let mut Mode = "";

	for (Key, Entry_Mode) in Adapter_Entries.iter() {
		if *Key == Row.Key.as_str() {
			Mode = *Entry_Mode;
		}
	}

	if Mode.is_empty() {
		return String::new();
	}

	let mut Out = String::new();

	Out.push_str("\t{\n");

	let _ = write!(Out, "\t\t\"Key\": \"{}\",\n", Row.Key);

	let _ = write!(Out, "\t\t\"Kind\": \"{}\",\n", Row.Kind);

	let _ = write!(Out, "\t\t\"Shape\": \"{}\",\n", Row.Shape);

	let _ = write!(Out, "\t\t\"Proxy\": \"{}\",\n", Row.Proxy);

	Out.push_str("\t\t\"Parameters\": [\n");

	for (Index, Name) in Row.Parameters.iter().enumerate() {
		let Comma = match Index + 1 < Row.Parameters.len() {
			true => ",",

			false => "",
		};

		let _ = write!(Out, "\t\t\t\"{Name}\"{Comma}\n");
	}

	Out.push_str("\t\t],\n");

	Out.push_str("\t\t\"Codecs\": [\n");

	for (Index, Name) in Row.Codecs.iter().enumerate() {
		let Comma = match Index + 1 < Row.Codecs.len() {
			true => ",",

			false => "",
		};

		let _ = write!(Out, "\t\t\t\"{Name}\"{Comma}\n");
	}

	Out.push_str("\t\t],\n");

	let _ = write!(Out, "\t\t\"Mode\": \"{Mode}\"\n");

	Out.push_str("\t},\n");

	Out
}

use std::fmt::Write as _;

use ::DeriveReverse::Reverse::Project::Route::Struct::Struct as Route;
use ::Generator::Runtime::Error::Result::Type;
