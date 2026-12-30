//! # DeriveDTO::DTO::Manifest::Allow: One Mountain-internal serde type that stays authored.
//!
//! ## Contract
//!
//! - `Struct`: One Mountain-internal serde type that stays authored.
//! - `Const`: Every Allow row in manifest order.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Manifest`; the parent module owns the shared
//!   contract.

/// One Mountain-internal serde type that stays authored.
#[derive(Debug, Clone, Copy)]
pub struct Struct {
	/// Mountain source path, repo-relative.
	pub Path:&'static str,

	/// The serde-derived Rust item name.
	pub Struct:&'static str,

	/// Why the type is not a wire DTO.
	pub Reason:&'static str,
}

/// Every Mountain-internal serde type that stays authored, in manifest order.
pub const Const:&[Struct] = &[
	Struct {
		Path:"Element/Mountain/Configuration/Source/ApplicationState/DTO/Surface/WebviewStateDTO.rs",

		Struct:"Struct",

		Reason:"Mountain-internal per-webview state cache; not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/ApplicationState/DTO/Surface/TerminalStateDTO.rs",

		Struct:"Struct",

		Reason:"Mountain-internal per-terminal state; not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/ApplicationState/DTO/Document/DocumentStateDTO.rs",

		Struct:"Struct",

		Reason:"Mountain-internal per-document state; not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/ApplicationState/DTO/Document/CustomDocumentStateDTO.rs",

		Struct:"Struct",

		Reason:"Mountain-internal custom-document state; not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/ApplicationState/DTO/Extension/ExtensionDescriptionStateDTO.rs",

		Struct:"Struct",

		Reason:"Mountain-internal extension-description cache; not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/ApplicationState/DTO/Workspace/MergedConfigurationStateDTO.rs",

		Struct:"Struct",

		Reason:"Mountain-internal merged configuration cache; not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/ApplicationState/DTO/Surface/OutputChannelStateDTO.rs",

		Struct:"Struct",

		Reason:"Mountain-internal output-channel state; not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/ApplicationState/DTO/Extension/ProviderRegistrationDTO.rs",

		Struct:"Struct",

		Reason:"Mountain-internal provider registration record; not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/ApplicationState/Internal/ExtensionScanner/LoadFromCache/CachedEntry.rs",

		Struct:"Struct",

		Reason:"Mountain-internal extension-scanner cache entry; persisted locally, not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/ApplicationState/Internal/ExtensionScanner/LoadFromCache/CacheBlob.rs",

		Struct:"Struct",

		Reason:"Mountain-internal extension-scanner cache blob; persisted locally, not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/Environment/Interface/WebviewProvider/WebviewLifecycleState.rs",

		Struct:"Enum",

		Reason:"Mountain-internal webview lifecycle state machine; not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/Environment/Runtime/TestProvider/TestControllerState.rs",

		Struct:"Struct",

		Reason:"Mountain-internal test-controller state; not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/Binary/Host/SingleInstance/Lock/Record.rs",

		Struct:"Struct",

		Reason:"Mountain-internal single-instance lock record; persisted locally, not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/Binary/Build/Support/CertificateManager/CertificateInfo.rs",

		Struct:"Struct",

		Reason:"Mountain-internal TLS certificate metadata; not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/RPC/Service/Windows/WindowRecord.rs",

		Struct:"Struct",

		Reason:"Mountain-internal window registry record; not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Security/SecurityContext.rs",

		Struct:"Struct",

		Reason:"Mountain-internal IPC security context; not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Security/SecurityEvent.rs",

		Struct:"Struct",

		Reason:"Mountain-internal IPC security audit event; not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Security/SecurityEventType.rs",

		Struct:"Enum",

		Reason:"Mountain-internal IPC security event kind; not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Security/Role.rs",

		Struct:"Struct",

		Reason:"Mountain-internal IPC security role; not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Security/Permission.rs",

		Struct:"Struct",

		Reason:"Mountain-internal IPC security permission; not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/IPC/AdvancedFeatures/MessageCache.rs",

		Struct:"Struct",

		Reason:"Mountain-internal advanced-feature message cache; not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/IPC/AdvancedFeatures/CachedMessage.rs",

		Struct:"Struct",

		Reason:"Mountain-internal cached message record; not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/MountainSandboxConfiguration.rs",

		Struct:"Struct",

		Reason:"Mountain-internal sandbox configuration; not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/MountainSandboxConfiguration/Versions.rs",

		Struct:"Struct",

		Reason:"Mountain-internal sandbox version manifest; not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/MountainSandboxConfiguration/NLSConfiguration.rs",

		Struct:"Struct",

		Reason:"Mountain-internal sandbox NLS configuration; not a wire DTO.",
	},
	Struct {
		Path:"Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/MountainSandboxConfiguration/ProductConfiguration.rs",

		Struct:"Struct",

		Reason:"Mountain-internal sandbox product configuration; not a wire DTO.",
	},
];
