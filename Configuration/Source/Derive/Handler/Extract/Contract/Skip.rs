//! # Derive::Handler::Extract::Contract::Skip: The helper modules under the handler tree that are not ARRT handlers.
//!
//! ## Contract
//!
//! - `Const`: The `::`-joined module paths under the handler tree that export a
//!   public `Fn`/`Route` helper but are not ARRT handler modules.
//! - `MUST` list a module here when it is a shared helper leaf created by
//!   decomposition; an unlisted module with no vocabulary/channel match and no
//!   `Derive::Handler::Override` row still fails generation.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Handler::Extract::Contract`; the parent module owns
//!   the shared contract.

/// The helper modules under the handler tree that are not ARRT handlers.
pub(crate) const Const:&[&str] = &[
	"Dispatch::Arguments::ID_Of",

	"Dispatch::Arguments::Name_Of",

	"Dispatch::Arguments::Text",

	"Dispatch::Checksum::Digest",

	"DispatchMatch::Invoke::MountainIPCInvoke",

	"DispatchMatch::Invoke::RegisterWindIPCHandlers",

	"Editor::TreeView::Change::CheckboxChanged",

	"Editor::TreeView::Resolve::HasResolve",

	"Editor::Webview::Context_Menu_Visible",

	"Editor::Webview::Ignore_Menu_Shortcuts",

	"Editor::Webview::Reference",

	"Entry::MountainIPCInvoke",

	"Entry::MountainIPCInvokeCorrelated",

	"Entry::RegisterWindIPCHandlers",

	"ExtensionManagement::Extension::ExtensionZIP::Directory_To_VSIX",

	"ExtensionManagement::ExtensionLock::Acquire::Lifecycle::Release_Window",

	"ExtensionManagement::ExtensionLock::Table::Lifecycle::DropState",

	"ExtensionManagement::ExtensionLock::Table::Lifecycle::GrantNext",

	"ExtensionManagement::ExtensionLock::Table::Lifecycle::Release_Window",

	"ExtensionManagement::ExtensionLock::Table::Query::Map",

	"ExtensionManagement::Extensions::ExtensionsGetInstalled::Generation::BumpScanGeneration",

	"ExtensionManagement::LanguageFeatures::Routing::Matches",

	"Native::ExternalTerminal::Defaults_From",

	"Native::KeyboardLayout::Info_From",

	"Native::KeyboardLayout::Read_InputSource",

	"Native::NativeHost::Clipboard::ClipboardPNG::Decode",

	"Native::NativeHost::Clipboard::ClipboardText::Read",

	"Native::NativeHost::Clipboard::ClipboardText::Write",

	"Native::NativeHost::Host::Info::HostProbe::Is_Admin",

	"Native::NativeHost::Host::Info::HostProbe::Is_Always_On_Top",

	"Native::NativeHost::Host::Info::HostProbe::Thermal_State",

	"Native::NativeHost::Host::Info::HostProbe::Toggle_Always_On_Top",

	"Native::NativeHost::Host::Info::HostProbe::Window_Count",

	"Native::NativeHost::Host::Process::HostMisc::Media::Get_App_Windows",

	"Native::NativeHost::Host::Process::HostMisc::Media::Get_Media_Access_Status",

	"Native::NativeHost::Host::Process::HostMisc::Notification::Clear_Toast",

	"Native::NativeHost::Host::Process::HostMisc::Notification::Clear_Toasts",

	"Native::NativeHost::Host::Process::HostMisc::Notification::Show_Toast",

	"Native::NativeHost::Host::Process::HostMisc::Proxy::Read_Proxy_Config_With_Package",

	"Native::NativeHost::Host::Process::HostMisc::Proxy::Resolve_Proxy_With_Package",

	"Native::NativeHost::Host::Process::HostMisc::Proxy::Windows_Get_String_Reg_Key",

	"Native::NativeHost::Host::Process::HostMisc::System::Profile_Renderer",

	"Native::NativeHost::Host::Process::HostMisc::System::Sync_System_Wide_Keybindings",

	"Native::NativeHost::Host::Process::HostMisc::System::Tracing",

	"Native::NativeHost::Host::Process::HostMisc::Window::Handle_Title_Double_Click",

	"Native::NativeHost::Host::Process::HostMisc::Window::Set_Window_Assignment_Context",

	"Native::NativeHost::Host::Process::HostMisc::Window::Set_Window_Folder_Location",

	"Native::NativeHost::Host::Process::HostMisc::Window::Set_Window_Ignore_Mouse_Events",

	"Native::NativeHost::Host::Process::HostMisc::Zip::Cancel_Zip_File",

	"Native::NativeHost::Host::Process::HostMisc::Zip::Create_Zip_File",

	"Native::NativeHost::Power::PowerSaveBlocker::Is_Started",

	"Native::NativeHost::Power::PowerSaveBlocker::On_Battery",

	"Native::NativeHost::Power::PowerSaveBlocker::Start",

	"Native::NativeHost::Power::PowerSaveBlocker::Stop",

	"Native::NativeHost::Shell::Capture::ScreenCapture::Capture_App_Window",

	"Native::NativeHost::Shell::Capture::ScreenCapture::Get_Screenshot",

	"Native::NativeHost::Window::Chrome::WindowExtras::Get_Active_Window_Position",

	"Native::NativeHost::Window::Chrome::WindowExtras::Get_Free_Disk_Space",

	"Native::NativeHost::Window::Chrome::WindowExtras::Get_Native_Window_Handle",

	"Native::NativeHost::Window::Chrome::WindowExtras::Get_Zoom",

	"Native::NativeHost::Window::Chrome::WindowExtras::Hide_Window",

	"Native::NativeHost::Window::Chrome::WindowExtras::Is_GPU_Compositing_Enabled",

	"Native::NativeHost::Window::Chrome::WindowExtras::Open_Window",

	"Native::NativeHost::Window::Chrome::WindowExtras::Request_Screen_Capture_Access",

	"Native::NativeHost::Window::Chrome::WindowExtras::Set_Application_Badge",

	"Native::NativeHost::Window::Chrome::WindowExtras::Set_Zoom",

	"Native::NativeHost::Window::Chrome::WindowExtras::Show_Window",

	"Native::Terminal::Session::PTYMisc::Acknowledge",

	"Native::Terminal::Session::PTYMisc::Clear_Buffer",

	"Native::Terminal::Session::PTYMisc::Get_CWD",

	"Native::Terminal::Session::PTYMisc::Get_Initial_CWD",

	"Native::Terminal::Session::PTYMisc::Send_Signal",

	"Native::Terminal::Session::PTYMisc::Shutdown_All",

	"Native::Watcher::Verbose",

	"Process::MCP::Clear",

	"Shared::LoggerRegistry::Table::Clear",

	"Shared::LoggerRegistry::Table::Deregister",

	"Shared::LoggerRegistry::Table::DeregisterFromArguments",

	"Shared::LoggerRegistry::Table::List",

	"Shared::LoggerRegistry::Table::Register",

	"Shared::LoggerRegistry::Table::RegisterFromArguments",

	"Shared::LoggerRegistry::View::SetVisibility",

	"Shared::LoggerRegistry::View::SetVisibilityFromArguments",

	"Shared::LoggerRegistry::View::Visibility",

	"Shared::PlatformOpener::Open_And_Wait",

	"Shared::PlatformOpener::Open_Detached",

	"Shared::Sign::Key",

	"Shared::Sign::New_Message_With",

	"Shared::Sign::Sign_With",

	"Shared::Sign::Validate_With",

	"Shared::URLHandler::Create_URI",

	"Shared::Utilities::Path::PathExtraction::PercentDecode",

	"Shared::Utilities::Path::UserdataDir::Resolve",

	"Shared::Utilities::Path::UserdataDir::ResolveConfiguration",

	"Shared::Utilities::Wire::JSONValueHelpers::Flag::ArgBool",

	"Shared::Utilities::Wire::JSONValueHelpers::Flag::ArgBoolTrue",

	"Shared::Utilities::Wire::JSONValueHelpers::Flag::ArgVal",

	"Shared::Utilities::Wire::JSONValueHelpers::Number::ArgF64",

	"Shared::Utilities::Wire::JSONValueHelpers::Number::ArgI64",

	"Shared::Utilities::Wire::JSONValueHelpers::Number::ArgU64",

	"Shared::Utilities::Wire::JSONValueHelpers::Number::ArgU64Or",

	"Shared::Utilities::Wire::JSONValueHelpers::Text::ArgStr",

	"Shared::Utilities::Wire::JSONValueHelpers::Text::ArgString",

	"Shared::Utilities::Wire::JSONValueHelpers::Text::ArgStringOr",

	"Shared::Utilities::Wire::JSONValueHelpers::Text::ReqStr",

	"Shared::Utilities::Wire::JSONValueHelpers::Text::ReqString",

	"SourceControl::Diagnostic::BootMarks::Dispatch::Get",

	"SourceControl::Diagnostic::BootMarks::Dispatch::Respond",

	"UserData::Update::Shared::Cache::Cache_Directory",

	"UserData::Update::Shared::Cache::Cached_Installer",

	"UserData::Update::Shared::Cache::Download_Asset",

	"UserData::Update::Shared::Cache::Is_Cached",

	"UserData::Update::Shared::Contract::Current_Version",

	"UserData::Update::Shared::Installer::Open_Installer",

	"UserData::Update::Shared::Installer::Open_Installer_Path",

	"UserData::Update::Shared::Installer::Verify_Installer",

	"UserData::Update::Shared::Installer::Verify_Size",

	"UserData::Update::Shared::Version::Compare_Version",

	"UserData::Update::Shared::Version::Latest_Release",

	"UserData::Update::Shared::Version::Platform_Asset",

	"UserData::Update::Shared::Version::Version_From_Name",

	"UserData::UserDataProfiles::Clear",

	"Workspace::ManagedSettings::Normalize::Entry::Managed",

	"Workspace::ManagedSettings::Normalize::Entry::Raw",

	"Workspace::ManagedSettings::Paths::ManagedFile",

	"Workspace::ManagedSettings::State::Policy::Controls",

	"Workspace::ManagedSettings::State::Policy::Definitions",

	"Workspace::ManagedSettings::State::Policy::Managed",

	"Workspace::ManagedSettings::State::Policy::NativeValue",
];
