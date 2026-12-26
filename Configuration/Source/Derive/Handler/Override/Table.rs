//! # Derive::Handler::Override::Table: The ARRT modules whose wire has no unique vocabulary or channel match.
//!
//! ## Contract
//!
//! - `Const`: The ARRT modules whose wire has no unique vocabulary or channel
//!   match.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Handler::Override`; the parent module owns the shared
//!   contract.

/// The ARRT modules whose wire has no unique vocabulary or channel match.
pub const Const:&[(&str, &str)] = &[
	("Telemetry::BrowserViewGroup", "browserViewGroup"),

	("Dispatch::Checksum::Route", "checksum"),

	("Editor::Configuration::Workbench", "configuration:workbench"),

	("Telemetry::Diagnostics::Route", "diagnostics"),

	("Shared::Encryption::Key::Dispatch::Fn", "encryption:key"),

	(
		"ExtensionManagement::Extension::ExtensionGetManifest",

		"extension:getManifest",
	),

	(
		"ExtensionManagement::Extension::ExtensionInstall::Fn",

		"extension:install",
	),

	(
		"ExtensionManagement::Extension::NotifyCocoonDeltaExtensions::Fn",

		"extension:notifyCocoonDeltaExtensions",
	),

	(
		"ExtensionManagement::Extension::ExtensionUninstall",

		"extension:uninstall",
	),

	(
		"ExtensionManagement::Extension::UserExtensionDirectory",

		"extension:userExtensionDirectory",
	),

	(
		"ExtensionManagement::Extension::VSIXPathFromArgs",

		"extension:vSIXPathFromArgs",
	),

	("ExtensionManagement::Extension::ExtensionZIP::Fn", "extension:zIP"),

	(
		"ExtensionManagement::ExtensionGalleryManifest::Route",

		"extensionGalleryManifest",
	),

	(
		"ExtensionManagement::ExtensionHost::StarterCreate::Fn",

		"extensionHost:starterCreate",
	),

	(
		"ExtensionManagement::ExtensionHost::DebugServiceClose::Dispatch::Fn",

		"extensionhostdebugservice:close",
	),

	(
		"ExtensionManagement::ExtensionHost::DebugServiceReload::Dispatch::Fn",

		"extensionhostdebugservice:reload",
	),

	(
		"ExtensionManagement::ExtensionHost::StarterWaitForExit::Fn",

		"extensionHostStarter:waitForExit",
	),

	(
		"ExtensionManagement::ExtensionLock::Acquire::Dispatch::Fn",

		"extensionLock:acquire",
	),

	(
		"ExtensionManagement::ExtensionLock::Release::Fn",

		"extensionLock:release",
	),

	(
		"ExtensionManagement::Extensions::ExtensionsGetInstalled::Dispatch::Fn",

		"extensions:getInstalled",
	),

	("ExtensionManagement::ExtensionTipsService", "extensionTipsService"),

	("Native::ExternalTerminal::Route", "externalTerminal"),

	("Native::FileSystem::Native::File::FileWatch::Fn", "file:watch"),

	(
		"Native::FileSystem::Native::File::FileCloneNative",

		"fileSystem:native:fileCloneNative",
	),

	(
		"Native::FileSystem::Native::Descriptor::FileCloseFd",

		"fileSystem:native:fileCloseFd",
	),

	(
		"Native::FileSystem::Native::File::FileDeleteNative",

		"fileSystem:native:fileDeleteNative",
	),

	(
		"Native::FileSystem::Native::File::FileExistsNative",

		"fileSystem:native:fileExistsNative",
	),

	(
		"Native::FileSystem::Native::File::FileMkdirNative",

		"fileSystem:native:fileMkdirNative",
	),

	(
		"Native::FileSystem::Native::Descriptor::FileOpenFd::Dispatch::Fn",

		"fileSystem:native:fileOpenFd",
	),

	(
		"Native::FileSystem::Native::File::FileReaddirNative",

		"fileSystem:native:fileReaddirNative",
	),

	(
		"Native::FileSystem::Native::Descriptor::FileReadFd",

		"fileSystem:native:fileReadFd",
	),

	(
		"Native::FileSystem::Native::File::FileReadNative",

		"fileSystem:native:fileReadNative",
	),

	(
		"Native::FileSystem::Native::Descriptor::FileRenameAtomic",

		"fileSystem:native:fileRenameAtomic",
	),

	(
		"Native::FileSystem::Native::File::FileRenameNative",

		"fileSystem:native:fileRenameNative",
	),

	(
		"Native::FileSystem::Native::File::FileStatNative",

		"fileSystem:native:fileStatNative",
	),

	(
		"Native::FileSystem::Native::Descriptor::FileWriteFd::Fn",

		"fileSystem:native:fileWriteFd",
	),

	(
		"Native::FileSystem::Native::File::FileWriteNative",

		"fileSystem:native:fileWriteNative",
	),

	("SourceControl::Git::Handle::HandleCancel", "git:handleCancel"),

	("SourceControl::Git::Handle::HandleCheckout", "git:handleCheckout"),

	("SourceControl::Git::Handle::HandleClone", "git:handleClone"),

	("SourceControl::Git::Handle::HandleExec", "git:handleExec"),

	("SourceControl::Git::Handle::HandleFetch", "git:handleFetch"),

	("SourceControl::Git::Handle::HandleIsAvailable", "git:handleIsAvailable"),

	("SourceControl::Git::Handle::HandlePull", "git:handlePull"),

	("SourceControl::Git::Handle::HandlePush", "git:handlePush"),

	(
		"SourceControl::Git::Handle::HandleRevListCount",

		"git:handleRevListCount",
	),

	("SourceControl::Git::Handle::HandleRevParse", "git:handleRevParse"),

	("SourceControl::Git::Shared::AsStringArray", "git:shared:asStringArray"),

	("SourceControl::Git::Shared::ClearPID", "git:shared:clearPID"),

	("SourceControl::Git::Shared::RegisterPID", "git:shared:registerPID"),

	("SourceControl::Git::Shared::ResolveCwd", "git:shared:resolveCwd"),

	("SourceControl::Git::Shared::RunGit::Fn", "git:shared:runGit"),

	(
		"SourceControl::Git::Shared::RunningProcesses",

		"git:shared:runningProcesses",
	),

	("SourceControl::Git::Shared::TakePID", "git:shared:takePID"),

	("ExtensionManagement::Grove::Contract::Route", "grove"),

	("Editor::UI::Keybinding::KeybindingResolve::Fn", "keybinding:resolve"),

	("Native::KeyboardLayout::Route", "keyboardLayout"),

	("ExtensionManagement::LanguageDetection", "languageDetection"),

	(
		"ExtensionManagement::LanguageFeatures::Routing::Route",

		"languageFeatures",
	),

	("ExtensionManagement::LanguagePacks", "languagePacks"),

	(
		"Workspace::ManagedSettings::FileGetManaged",

		"managedSettings:fileGetManaged",
	),

	("Workspace::ManagedSettings::FileGetRaw", "managedSettings:fileGetRaw"),

	(
		"Workspace::ManagedSettings::NativeGetManaged",

		"managedSettings:nativeGetManaged",
	),

	(
		"Workspace::ManagedSettings::NativeUpdatePolicyDefinitions",

		"managedSettings:nativeUpdatePolicyDefinitions",
	),

	("Process::MCP", "mCP"),

	("Editor::Model::Document::ModelUpdateContent::Fn", "model:updateContent"),

	("Native::NativeHost::Clipboard::ClipboardHas", "nativeHost:clipboardHas"),

	(
		"Native::NativeHost::Clipboard::ClipboardPNG::Fn",

		"nativeHost:clipboardPNG",
	),

	(
		"Native::NativeHost::Clipboard::ClipboardReadBuffer",

		"nativeHost:clipboardReadBuffer",
	),

	(
		"Native::NativeHost::Clipboard::ClipboardReadFindText",

		"nativeHost:clipboardReadFindText",
	),

	(
		"Native::NativeHost::Clipboard::ClipboardReadImage",

		"nativeHost:clipboardReadImage",
	),

	(
		"Native::NativeHost::Clipboard::ClipboardReadText",

		"nativeHost:clipboardReadText",
	),

	(
		"Native::NativeHost::Clipboard::ClipboardTriggerPaste",

		"nativeHost:clipboardTriggerPaste",
	),

	(
		"Native::NativeHost::Clipboard::ClipboardWriteBuffer",

		"nativeHost:clipboardWriteBuffer",
	),

	(
		"Native::NativeHost::Clipboard::ClipboardWriteFindText",

		"nativeHost:clipboardWriteFindText",
	),

	(
		"Native::NativeHost::Clipboard::ClipboardWriteImage::Fn",

		"nativeHost:clipboardWriteImage",
	),

	(
		"Native::NativeHost::Clipboard::ClipboardWriteText",

		"nativeHost:clipboardWriteText",
	),

	(
		"Native::NativeHost::Window::Chrome::CloseWindow",

		"nativeHost:closeWindow",
	),

	("Native::NativeHost::Host::Process::Exit", "nativeHost:exit"),

	(
		"Native::NativeHost::Shell::Port::FindFreePort",

		"nativeHost:findFreePort",
	),

	(
		"Native::NativeHost::Window::Chrome::FocusWindow",

		"nativeHost:focusWindow",
	),

	(
		"Native::NativeHost::Host::Info::GetColorScheme::Fn",

		"nativeHost:getColorScheme",
	),

	(
		"Native::NativeHost::Host::Info::GetEnvironmentPaths",

		"nativeHost:getEnvironmentPaths",
	),

	(
		"Native::NativeHost::Host::Info::GetSystemIdleState",

		"nativeHost:getSystemIdleState",
	),

	(
		"Native::NativeHost::Host::Info::GetSystemIdleTime",

		"nativeHost:getSystemIdleTime",
	),

	(
		"Native::NativeHost::Host::Info::GetWebSocketConfig",

		"nativeHost:getWebSocketConfig",
	),

	("Native::NativeHost::Window::Chrome::GetWindows", "nativeHost:getWindows"),

	(
		"Native::NativeHost::Host::Info::HasWSLFeatureInstalled",

		"nativeHost:hasWSLFeatureInstalled",
	),

	(
		"Native::NativeHost::Shell::Install::InstallShellCommand::Dispatch::Fn",

		"nativeHost:installShellCommand",
	),

	(
		"Native::NativeHost::Window::Geometry::IsFullscreen",

		"nativeHost:isFullScreen",
	),

	(
		"Native::NativeHost::Window::Geometry::IsMaximized",

		"nativeHost:isMaximized",
	),

	("Native::NativeHost::Shell::Port::IsPortFree", "nativeHost:isPortFree"),

	(
		"Native::NativeHost::Host::Info::IsRunningUnderARM64Translation",

		"nativeHost:isRunningUnderARM64Translation",
	),

	(
		"Native::NativeHost::Host::Process::KillProcess",

		"nativeHost:killProcess",
	),

	(
		"Native::NativeHost::Window::Geometry::MaximizeWindow",

		"nativeHost:maximizeWindow",
	),

	(
		"Native::NativeHost::Window::Geometry::MinimizeWindow",

		"nativeHost:minimizeWindow",
	),

	(
		"Native::NativeHost::Shell::Open::MoveItemToTrash",

		"nativeHost:moveItemToTrash",
	),

	(
		"Native::NativeHost::Window::Chrome::OnDidChangeMaximizeState",

		"nativeHost:onDidChangeMaximizeState",
	),

	(
		"Native::NativeHost::Window::Chrome::OpenAuxiliaryWindow::Fn",

		"nativeHost:openAuxiliaryWindow",
	),

	(
		"Native::NativeHost::Shell::Open::OpenDevTools",

		"nativeHost:openDevTools",
	),

	(
		"Native::NativeHost::Shell::Open::OpenExternal::Dispatch::Fn",

		"nativeHost:openExternal",
	),

	(
		"Native::NativeHost::Host::Info::OSProperties::Fn",

		"nativeHost:oSProperties",
	),

	(
		"Native::NativeHost::Host::Info::OSStatistics::Fn",

		"nativeHost:oSStatistics",
	),

	("Native::NativeHost::Shell::Dialog::PickFolder", "nativeHost:pickFolder"),

	(
		"Native::NativeHost::Window::Geometry::PositionWindow",

		"nativeHost:positionWindow",
	),

	("Native::NativeHost::Host::Process::Quit", "nativeHost:quit"),

	("Native::NativeHost::Host::Process::Relaunch", "nativeHost:relaunch"),

	("Native::NativeHost::Host::Process::Reload::Fn", "nativeHost:reload"),

	("Native::NativeHost::Host::Info::ResolveProxy", "nativeHost:resolveProxy"),

	(
		"Native::NativeHost::Window::Chrome::SetDocumentEdited",

		"nativeHost:setDocumentEdited",
	),

	(
		"Native::NativeHost::Window::Geometry::SetMinimumSize",

		"nativeHost:setMinimumSize",
	),

	(
		"Native::NativeHost::Window::Chrome::SetRepresentedFilename",

		"nativeHost:setRepresentedFilename",
	),

	("Native::NativeHost::Window::Chrome::SetTitle", "nativeHost:setTitle"),

	(
		"Native::NativeHost::Window::Chrome::SetWindowAlwaysOnTop",

		"nativeHost:setWindowAlwaysOnTop",
	),

	(
		"Native::NativeHost::Shell::Open::ShowItemInFolder",

		"nativeHost:showItemInFolder",
	),

	(
		"Native::NativeHost::Shell::Dialog::ShowMessageBox",

		"nativeHost:showMessageBox",
	),

	(
		"Native::NativeHost::Shell::Dialog::ShowOpenDialog",

		"nativeHost:showOpenDialog",
	),

	(
		"Native::NativeHost::Shell::Dialog::ShowSaveDialog",

		"nativeHost:showSaveDialog",
	),

	(
		"Native::NativeHost::Shell::Dialog::ShowSaveDialogUI",

		"nativeHost:showSaveDialogUI",
	),

	(
		"Native::NativeHost::Power::StartPowerSaveBlocker",

		"nativeHost:startPowerSaveBlocker",
	),

	(
		"Native::NativeHost::Shell::Open::ToggleDevTools",

		"nativeHost:toggleDevTools",
	),

	(
		"Native::NativeHost::Window::Geometry::ToggleFullScreen",

		"nativeHost:toggleFullScreen",
	),

	(
		"Native::NativeHost::Window::Chrome::ToggleWindowAlwaysOnTop",

		"nativeHost:toggleWindowAlwaysOnTop",
	),

	(
		"Native::NativeHost::Shell::Install::UninstallShellCommand::Fn",

		"nativeHost:uninstallShellCommand",
	),

	(
		"Native::NativeHost::Window::Geometry::UnmaximizeWindow",

		"nativeHost:unmaximizeWindow",
	),

	("Process::Playwright", "playwright"),

	("Shared::Policy", "policy"),

	("Process::ProcessTunnel", "processTunnel"),

	("Process::RemoteTunnel", "remoteTunnel"),

	("Editor::Search::FindInFiles::Fn", "search:findInFiles"),

	(
		"ExtensionManagement::SharedWebContentExtractor",

		"sharedWebContentExtractor",
	),

	("Shared::Sign", "sign"),

	("Dispatch::Sky::Fn", "sky"),

	("Editor::Storage::Operations::StorageIsUsed::Fn", "storage:isUsed"),

	("Telemetry::Telemetry", "telemetry"),

	("Native::Terminal::LocalPTY::AttachToProcess", "terminal:attachToProcess"),

	(
		"Native::Terminal::LocalPTY::DetachFromProcess",

		"terminal:detachFromProcess",
	),

	(
		"Native::Terminal::LocalPTY::LocalPTYGetDefaultShell",

		"terminal:localPTYGetDefaultShell",
	),

	(
		"Native::Terminal::Session::ReviveTerminalProcesses",

		"terminal:reviveTerminalProcesses",
	),

	(
		"Native::Terminal::Session::SerializeTerminalState",

		"terminal:serializeTerminalState",
	),

	("Telemetry::TestResults::Route", "testResults"),

	("Editor::TreeView::Query::Fn", "treeView"),

	("Shared::URLHandler::Route", "uRLHandler"),

	("Shared::URLService::Route", "uRLService"),

	("UserData::UserDataProfiles", "userDataProfiles"),

	("UserData::UserDataSync", "userDataSync"),

	("UserData::UserDataSyncUtil", "userDataSyncUtil"),

	(
		"Shared::Utilities::Path::ApplicationRoot::Get",

		"utilities:applicationRoot:get",
	),

	(
		"Shared::Utilities::Path::ApplicationRoot::Set",

		"utilities:applicationRoot:set",
	),

	("Shared::Utilities::Wire::BufferBytes", "utilities:bufferBytes"),

	("Shared::Utilities::Wire::ChannelPriority", "utilities:channelPriority"),

	("Shared::Utilities::Wire::CocoonPayload", "utilities:cocoonPayload"),

	("Shared::Utilities::Path::FiddeeRoot", "utilities:fiddeeRoot"),

	(
		"Shared::Utilities::Wire::JSONValueHelpers::Text::Fn",

		"utilities:jSONValueHelpers",
	),

	(
		"Shared::Utilities::Path::LocalhostURL::Get",

		"utilities:localhostURL:get",
	),

	(
		"Shared::Utilities::Path::LocalhostURL::Set",

		"utilities:localhostURL:set",
	),

	("Shared::Utilities::Wire::MetadataEncoding", "utilities:metadataEncoding"),

	("Shared::Utilities::Wire::NewID::Fn", "utilities:newID"),

	("Shared::Utilities::Path::PathExtraction::Fn", "utilities:pathExtraction"),

	(
		"Shared::Utilities::Path::RecentlyOpened::Mutate",

		"utilities:recentlyOpened:mutate",
	),

	(
		"Shared::Utilities::Path::RecentlyOpened::Path",

		"utilities:recentlyOpened:path",
	),

	(
		"Shared::Utilities::Path::RecentlyOpened::Read",

		"utilities:recentlyOpened:read",
	),

	(
		"Shared::Utilities::Path::UserdataDir::Ensure",

		"utilities:userdataDir:ensure",
	),

	("Shared::Utilities::Path::UserdataDir::Get", "utilities:userdataDir:get"),

	("Shared::Utilities::Path::UserdataDir::Set", "utilities:userdataDir:set"),

	("Process::UtilityProcessWorker", "utilityProcessWorker"),

	("Telemetry::V8InspectProfiling::Route", "v8InspectProfiling"),

	("Native::Watcher::Route", "watcher"),

	("Editor::Webview::Route", "webview"),
];
