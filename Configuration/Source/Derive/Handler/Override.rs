//! # Derive::Handler::Override: explicit ARRT module-to-wire pins
//!
//! ## Contract
//!
//! - `Table`: the `(Module, Wire)` pairs for ARRT handler modules whose wire is
//!   not resolved uniquely from `Store::Vocabulary::IPC` or
//!   `Common::IPC::Channel`; every row is an explicit decision, never inferred.
//! - `Fn(Module:&str) -> Option<&'static str>`: the pinned wire for one
//!   `::`-joined module path, or `None` when the table does not name it.
//! - `MUST` keep the pairs in the registry's wire-name order so a diff reads as
//!   a ledger (mechanism: the `Table` array).
//! - `MUST NOT` derive a wire from the path; an unlisted module returns `None`
//!   and `Extract::Join` refuses it.
//!
//! ## Limits
//!
//! - Does not check that a pinned wire is present in the dispatch arms or in
//!   the handler registry; `Test::DispatchRoutes` and the registry render
//!   remain the cross-checks.
//!
//! Because: a path-derived wire hides a handler that no vocabulary or channel
//! owns, so the fallback is made explicit and a new handler without a row
//! fails generation instead of inventing a name.

/// The ARRT modules whose wire has no unique vocabulary or channel match.
pub const Table:&[(&str, &str)] = &[
	("BrowserViewGroup", "browserViewGroup"),
	("Checksum", "checksum"),
	("Configuration::Workbench", "configuration:workbench"),
	("Diagnostics", "diagnostics"),
	("Encryption::Key", "encryption:key"),
	("Extension::ExtensionGetManifest", "extension:getManifest"),
	("Extension::ExtensionInstall", "extension:install"),
	(
		"Extension::NotifyCocoonDeltaExtensions",
		"extension:notifyCocoonDeltaExtensions",
	),
	("Extension::ExtensionUninstall", "extension:uninstall"),
	("Extension::UserExtensionDirectory", "extension:userExtensionDirectory"),
	("Extension::VSIXPathFromArgs", "extension:vSIXPathFromArgs"),
	("ExtensionGalleryManifest", "extensionGalleryManifest"),
	("ExtensionHost::StarterCreate", "extensionHost:starterCreate"),
	("ExtensionTipsService", "extensionTipsService"),
	("ExternalTerminal", "externalTerminal"),
	(
		"FileSystem::Native::FileCloneNative",
		"fileSystem:native:fileCloneNative",
	),
	("FileSystem::Native::FileCloseFd", "fileSystem:native:fileCloseFd"),
	(
		"FileSystem::Native::FileDeleteNative",
		"fileSystem:native:fileDeleteNative",
	),
	(
		"FileSystem::Native::FileExistsNative",
		"fileSystem:native:fileExistsNative",
	),
	(
		"FileSystem::Native::FileMkdirNative",
		"fileSystem:native:fileMkdirNative",
	),
	("FileSystem::Native::FileOpenFd", "fileSystem:native:fileOpenFd"),
	("FileSystem::Native::FileReadFd", "fileSystem:native:fileReadFd"),
	("FileSystem::Native::FileReadNative", "fileSystem:native:fileReadNative"),
	(
		"FileSystem::Native::FileReaddirNative",
		"fileSystem:native:fileReaddirNative",
	),
	(
		"FileSystem::Native::FileRenameAtomic",
		"fileSystem:native:fileRenameAtomic",
	),
	(
		"FileSystem::Native::FileRenameNative",
		"fileSystem:native:fileRenameNative",
	),
	("FileSystem::Native::FileStatNative", "fileSystem:native:fileStatNative"),
	("FileSystem::Native::FileWriteFd", "fileSystem:native:fileWriteFd"),
	(
		"FileSystem::Native::FileWriteNative",
		"fileSystem:native:fileWriteNative",
	),
	("Git::HandleCancel", "git:handleCancel"),
	("Git::HandleCheckout", "git:handleCheckout"),
	("Git::HandleClone", "git:handleClone"),
	("Git::HandleExec", "git:handleExec"),
	("Git::HandleFetch", "git:handleFetch"),
	("Git::HandleIsAvailable", "git:handleIsAvailable"),
	("Git::HandlePull", "git:handlePull"),
	("Git::HandlePush", "git:handlePush"),
	("Git::HandleRevListCount", "git:handleRevListCount"),
	("Git::HandleRevParse", "git:handleRevParse"),
	("Git::Shared::AsStringArray", "git:shared:asStringArray"),
	("Git::Shared::ClearPID", "git:shared:clearPID"),
	("Git::Shared::RegisterPID", "git:shared:registerPID"),
	("Git::Shared::ResolveCwd", "git:shared:resolveCwd"),
	("Git::Shared::RunGit", "git:shared:runGit"),
	("Git::Shared::RunningProcesses", "git:shared:runningProcesses"),
	("Git::Shared::TakePID", "git:shared:takePID"),
	("Grove", "grove"),
	("KeyboardLayout", "keyboardLayout"),
	("LanguageDetection", "languageDetection"),
	("LanguageFeatures", "languageFeatures"),
	("LanguagePacks", "languagePacks"),
	("MCP", "mCP"),
	("ManagedSettings::FileGetManaged", "managedSettings:fileGetManaged"),
	("ManagedSettings::FileGetRaw", "managedSettings:fileGetRaw"),
	("ManagedSettings::NativeGetManaged", "managedSettings:nativeGetManaged"),
	(
		"ManagedSettings::NativeUpdatePolicyDefinitions",
		"managedSettings:nativeUpdatePolicyDefinitions",
	),
	("NativeHost::ClipboardHas", "nativeHost:clipboardHas"),
	("NativeHost::ClipboardPNG", "nativeHost:clipboardPNG"),
	("NativeHost::ClipboardReadBuffer", "nativeHost:clipboardReadBuffer"),
	("NativeHost::ClipboardReadFindText", "nativeHost:clipboardReadFindText"),
	("NativeHost::ClipboardReadImage", "nativeHost:clipboardReadImage"),
	("NativeHost::ClipboardReadText", "nativeHost:clipboardReadText"),
	("NativeHost::ClipboardTriggerPaste", "nativeHost:clipboardTriggerPaste"),
	("NativeHost::ClipboardWriteBuffer", "nativeHost:clipboardWriteBuffer"),
	("NativeHost::ClipboardWriteFindText", "nativeHost:clipboardWriteFindText"),
	("NativeHost::ClipboardWriteImage", "nativeHost:clipboardWriteImage"),
	("NativeHost::ClipboardWriteText", "nativeHost:clipboardWriteText"),
	("NativeHost::GetColorScheme", "nativeHost:getColorScheme"),
	("NativeHost::OSProperties", "nativeHost:oSProperties"),
	("NativeHost::OSStatistics", "nativeHost:oSStatistics"),
	("NativeHost::PickFolder", "nativeHost:pickFolder"),
	("NativeHost::ShowSaveDialogUI", "nativeHost:showSaveDialogUI"),
	("Playwright", "playwright"),
	("Policy", "policy"),
	("ProcessTunnel", "processTunnel"),
	("RemoteTunnel", "remoteTunnel"),
	("SharedWebContentExtractor", "sharedWebContentExtractor"),
	("Sign", "sign"),
	("Sky", "sky"),
	("Telemetry", "telemetry"),
	("Terminal::AttachToProcess", "terminal:attachToProcess"),
	("Terminal::DetachFromProcess", "terminal:detachFromProcess"),
	("Terminal::LocalPTYGetDefaultShell", "terminal:localPTYGetDefaultShell"),
	("Terminal::ReviveTerminalProcesses", "terminal:reviveTerminalProcesses"),
	("Terminal::SerializeTerminalState", "terminal:serializeTerminalState"),
	("TestResults", "testResults"),
	("TreeView", "treeView"),
	("URLHandler", "uRLHandler"),
	("URLService", "uRLService"),
	("UserDataProfiles", "userDataProfiles"),
	("UserDataSync", "userDataSync"),
	("UserDataSyncUtil", "userDataSyncUtil"),
	("Utilities::ApplicationRoot::Get", "utilities:applicationRoot:get"),
	("Utilities::ApplicationRoot::Set", "utilities:applicationRoot:set"),
	("Utilities::BufferBytes", "utilities:bufferBytes"),
	("Utilities::ChannelPriority", "utilities:channelPriority"),
	("Utilities::CocoonPayload", "utilities:cocoonPayload"),
	("Utilities::FiddeeRoot", "utilities:fiddeeRoot"),
	("Utilities::JSONValueHelpers", "utilities:jSONValueHelpers"),
	("Utilities::LocalhostURL::Get", "utilities:localhostURL:get"),
	("Utilities::LocalhostURL::Set", "utilities:localhostURL:set"),
	("Utilities::MetadataEncoding", "utilities:metadataEncoding"),
	("Utilities::NewID", "utilities:newID"),
	("Utilities::PathExtraction", "utilities:pathExtraction"),
	("Utilities::RecentlyOpened::Mutate", "utilities:recentlyOpened:mutate"),
	("Utilities::RecentlyOpened::Path", "utilities:recentlyOpened:path"),
	("Utilities::RecentlyOpened::Read", "utilities:recentlyOpened:read"),
	("Utilities::UserdataDir::Ensure", "utilities:userdataDir:ensure"),
	("Utilities::UserdataDir::Get", "utilities:userdataDir:get"),
	("Utilities::UserdataDir::Set", "utilities:userdataDir:set"),
	("UtilityProcessWorker", "utilityProcessWorker"),
	("V8InspectProfiling", "v8InspectProfiling"),
	("Watcher", "watcher"),
	("Webview", "webview"),
];

/// The explicit wire for one ARRT module path, when the table names it.
pub fn Fn(Module:&str) -> Option<&'static str> {
	for (Each, Wire) in Table {
		if *Each == Module {
			return Some(*Wire);
		}
	}

	None
}
