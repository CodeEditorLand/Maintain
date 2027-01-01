//! # DeriveDTO::DTO::Manifest::Pending: One Mountain wire type still waiting for a Common DTO.
//!
//! ## Contract
//!
//! - `ManifestPending`: One Mountain wire type still waiting for a Common DTO.
//! - `Const`: Every Pending row in manifest order.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Manifest`; the parent module owns the shared
//!   contract.

/// One Mountain wire type still waiting for a Common DTO.
#[derive(Debug, Clone, Copy)]
pub struct ManifestPending {
	/// Mountain source path, repo-relative.
	pub Path: &'static str,

	/// The serde-derived Rust item name.
	pub Struct: &'static str,

	/// The Common DTO family the shape belongs to.
	pub Family: &'static str,

	/// The missing Common shape.
	pub Missing: &'static str,

	/// The Common owner that will add the shape.
	pub Owner: &'static str,
}

/// Every Mountain wire type still waiting for a Common DTO, in manifest order.
pub const Const: &[ManifestPending] = &[
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Keybindings/KeybindingEntry.rs",

		Struct: "Struct",

		Family: "Keybinding",

		Missing: "Common Keybinding has no DTO module for KeybindingEntry.",

		Owner: "Common::Keybinding",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/Environment/Language/KeybindingProvider/State/KeybindingRule.rs",

		Struct: "Struct",

		Family: "Keybinding",

		Missing: "Common Keybinding has no DTO module for KeybindingRule.",

		Owner: "Common::Keybinding",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/RPC/Service/Telemetry/TraceSpan.rs",

		Struct: "Struct",

		Family: "Telemetry",

		Missing: "Common Telemetry has no DTO module for TraceSpan.",

		Owner: "Common::Telemetry",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/RPC/Service/Telemetry/ServiceMetrics.rs",

		Struct: "Struct",

		Family: "Telemetry",

		Missing: "Common Telemetry has no DTO module for ServiceMetrics.",

		Owner: "Common::Telemetry",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/RPC/Service/Vine/VineServiceStatus.rs",

		Struct: "Enum",

		Family: "Vine",

		Missing: "Common has no Vine DTO module for VineServiceStatus.",

		Owner: "Common::Vine",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/RPC/Service/Vine/VineConnectionInfo.rs",

		Struct: "Struct",

		Family: "Vine",

		Missing: "Common has no Vine DTO module for VineConnectionInfo.",

		Owner: "Common::Vine",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/Binary/IPC/Workspace/VineSubscribeCommand/NotificationFramePayload.rs",

		Struct: "Struct",

		Family: "Vine",

		Missing: "Common has no Vine DTO module for NotificationFramePayload.",

		Owner: "Common::Vine",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/RPC/Service/Commands/Command.rs",

		Struct: "Struct",

		Family: "Command",

		Missing: "Common Command has no DTO module for Command::Struct.",

		Owner: "Common::Command",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/Environment/Interface/UserInterfaceProvider/Types/UserInterfaceRequest.rs",

		Struct: "Struct",

		Family: "UserInterface",

		Missing: "Common UserInterface::DTO lacks the UserInterfaceRequest<TPayload> envelope.",

		Owner: "Common::UserInterface",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/Environment/Interface/WebviewProvider/Messaging/Types/WebviewMessage.rs",

		Struct: "Struct",

		Family: "Webview",

		Missing: "Common Webview::DTO lacks WebviewMessage.",

		Owner: "Common::Webview",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/Environment/Interface/WebviewProvider/WebviewMessage.rs",

		Struct: "Struct",

		Family: "Webview",

		Missing: "Common Webview::DTO lacks WebviewMessage.",

		Owner: "Common::Webview",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/ConfigurationBridge/ConfigurationStatus.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks ConfigurationStatus.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/ChannelServer/Contract/ChannelFrame.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks ChannelFrame.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/ChannelServer/Contract/ChannelReply.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks ChannelReply.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Server/TauriIPCMessage.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks TauriIPCMessage.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Server/ConnectionStatus.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks the TauriIPCServer ConnectionStatus.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Security/EncryptedMessage.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks EncryptedMessage.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/Common/ServiceInfo/ServiceState.rs",

		Struct: "Enum",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks ServiceState.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/Common/ServiceInfo/ServicePerformance.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks ServicePerformance.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/Common/ServiceInfo/ServiceInfo.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks ServiceInfo.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/Common/ServiceInfo/ServiceEndpoint.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks ServiceEndpoint.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/Common/PerformanceMetrics/PerformanceMetrics.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks PerformanceMetrics.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/AdvancedFeatures/PerformanceStats.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks PerformanceStats.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/AdvancedFeatures/CollaborationSession.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks CollaborationSession.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/AdvancedFeatures/CollaborationPermissions.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks CollaborationPermissions.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/WindDesktopConfiguration.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks WindDesktopConfiguration.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/Types/Profiles.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks Profiles.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/Types/OSInfo.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks OSInfo.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/Types/Logger.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks Logger.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/Types/FileToOpenOrCreate.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks FileToOpenOrCreate.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/Types/FileToDiff.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks FileToDiff.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/Types/FilesToWait.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks FilesToWait.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/Document/SyncStatus.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks SyncStatus.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/UI/RealTimeUpdate.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks RealTimeUpdate.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/StatusReporter/Health/HealthMonitor.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks StatusReporter::HealthMonitor.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/StatusReporter/Health/HealthIssueType.rs",

		Struct: "Enum",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks StatusReporter::HealthIssueType.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/StatusReporter/Health/HealthIssue.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks StatusReporter::HealthIssue.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/StatusReporter/Report/ConnectionStatus.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks StatusReporter::ConnectionStatus.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/StatusReporter/Report/ComprehensiveStatusReport.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks StatusReporter::ComprehensiveStatusReport.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/StatusReporter/Health/SeverityLevel.rs",

		Struct: "Enum",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks StatusReporter::SeverityLevel.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/StatusReporter/Health/ServiceStatus.rs",

		Struct: "Enum",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks StatusReporter::ServiceStatus.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/StatusReporter/Health/ServiceRegistry.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks StatusReporter::ServiceRegistry.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/StatusReporter/Health/ServiceMetrics.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks StatusReporter::ServiceMetrics.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/StatusReporter/Health/ServiceInfo.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks StatusReporter::ServiceInfo.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/StatusReporter/Report/PerformanceMetrics.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks StatusReporter::PerformanceMetrics.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/StatusReporter/Report/MessageStats.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks StatusReporter::MessageStats.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/StatusReporter/Report/IPCStatusReport.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks StatusReporter::IPCStatusReport.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/Common/HealthStatus/HealthMonitor.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks HealthStatus::HealthMonitor.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/Common/HealthStatus/HealthIssue.rs",

		Struct: "Enum",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks HealthStatus::HealthIssue.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/Common/ConnectionStatus/ConnectionState.rs",

		Struct: "Enum",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks ConnectionState.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/Common/ConnectionStatus.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks the Common ConnectionStatus.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/Common/MessageType/IPCCommand/Enum.rs",

		Struct: "Enum",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks IPCCommand::Enum.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/Common/MessageType/IPCCommand.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks IPCCommand::MessageTypeIPCCommandRow.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/Common/MessageType/IPCMessage.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks IPCMessage.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/IPC/Common/MessageType/IPCResponse.rs",

		Struct: "Struct",

		Family: "IPC",

		Missing: "Common IPC::DTO lacks IPCResponse.",

		Owner: "Common::IPC",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/Binary/Build/Support/DNSCommands/DTO/ZoneRecord.rs",

		Struct: "Struct",

		Family: "DNS",

		Missing: "Common has no DNS DTO module for ZoneRecord.",

		Owner: "Common::DNS",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/Binary/Build/Support/DNSCommands/DTO/ForwardAllowList.rs",

		Struct: "Struct",

		Family: "DNS",

		Missing: "Common has no DNS DTO module for ForwardAllowList.",

		Owner: "Common::DNS",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/Binary/Build/Support/DNSCommands/DTO/ZoneInfo.rs",

		Struct: "Struct",

		Family: "DNS",

		Missing: "Common has no DNS DTO module for ZoneInfo.",

		Owner: "Common::DNS",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/Binary/Build/Support/DNSCommands/DTO/DNSResolutionResult.rs",

		Struct: "Struct",

		Family: "DNS",

		Missing: "Common has no DNS DTO module for DNSResolutionResult.",

		Owner: "Common::DNS",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/Binary/Build/Support/DNSCommands/DTO/DNSServerInfo.rs",

		Struct: "Struct",

		Family: "DNS",

		Missing: "Common has no DNS DTO module for DNSServerInfo.",

		Owner: "Common::DNS",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/Binary/Build/Support/DNSCommands/DTO/DNSHealthStatus.rs",

		Struct: "Struct",

		Family: "DNS",

		Missing: "Common has no DNS DTO module for DNSHealthStatus.",

		Owner: "Common::DNS",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/Environment/Runtime/DiagnosticProvider/History/Entry.rs",

		Struct: "Struct",

		Family: "Diagnostic",

		Missing: "Common Diagnostic::DTO lacks the bounded diagnostic history entry shape (Entry).",

		Owner: "Common::Diagnostic",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/Environment/Runtime/DiagnosticProvider/Suppression/Rule.rs",

		Struct: "Struct",

		Family: "Diagnostic",

		Missing: "Common Diagnostic::DTO lacks the diagnostic suppression rule shape (Rule).",

		Owner: "Common::Diagnostic",
	},
	ManifestPending {
		Path: "Element/Mountain/Configuration/Source/Environment/Runtime/TerminalProvider/Contract/ImplTerminalProvider/TerminalDataEvent.rs",

		Struct: "Struct",

		Family: "Terminal",

		Missing: "Common Terminal DTO lacks the sky://terminal/data event payload shape (TerminalDataEvent).",

		Owner: "Common::Terminal",
	},
];

/// Validates one ManifestPending row: Path is required.
pub fn Validate_ManifestPending(Body: &ManifestPending) -> Result<(), String> {
	if Body.Path.trim().is_empty() {
		return Err(String::from("DeriveDTOManifestPending: Path is required"));
	}

	Ok(())
}

// Canonical DeriveDTOManifestPending Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ManifestPendingKind,
	"DeriveDTOManifestPending",
	ManifestPending,
	Columns = ["Path", "Struct", "Family", "Missing", "Owner"],
	Validate = Validate_ManifestPending
);

/// Canonical Container row for one ManifestPending.
pub type ManifestPendingContainer = Carrier::Row<ManifestPendingKind>;

impl ManifestPending {
	/// Wraps this ManifestPending row as one canonical Container row.
	pub fn As_Container(&self) -> ManifestPendingContainer {
		ManifestPendingContainer::From_Body(
			format!("DeriveDTOManifestPending:{}", self.Path),
			self.clone(),
		)
	}
}
