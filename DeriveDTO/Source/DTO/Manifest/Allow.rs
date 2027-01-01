//! # DeriveDTO::DTO::Manifest::Allow: One Mountain-internal serde type that stays authored.
//!
//! ## Contract
//!
//! - `ManifestAllow`: One Mountain-internal serde type that stays authored.
//! - `Const`: Every Allow row in manifest order.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Manifest`; the parent module owns the shared
//!   contract.

/// One Mountain-internal serde type that stays authored.
#[derive(Debug, Clone, Copy)]
pub struct ManifestAllow {
	/// Mountain source path, repo-relative.
	pub Path: &'static str,

	/// The serde-derived Rust item name.
	pub Struct: &'static str,

	/// Why the type is not a wire DTO.
	pub Reason: &'static str,
}

/// Every Mountain-internal serde type that stays authored, in manifest order.
pub const Const: &[ManifestAllow] = &[
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/ApplicationState/DTO/Surface/WebviewStateDTO.rs",

		Struct: "Struct",

		Reason: "Mountain-internal per-webview state cache; not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/ApplicationState/DTO/Surface/TerminalStateDTO.rs",

		Struct: "Struct",

		Reason: "Mountain-internal per-terminal state; not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/ApplicationState/DTO/Document/DocumentStateDTO.rs",

		Struct: "Struct",

		Reason: "Mountain-internal per-document state; not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/ApplicationState/DTO/Document/CustomDocumentStateDTO.rs",

		Struct: "Struct",

		Reason: "Mountain-internal custom-document state; not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/ApplicationState/DTO/Extension/ExtensionDescriptionStateDTO.rs",

		Struct: "Struct",

		Reason: "Mountain-internal extension-description cache; not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/ApplicationState/DTO/Workspace/MergedConfigurationStateDTO.rs",

		Struct: "Struct",

		Reason: "Mountain-internal merged configuration cache; not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/ApplicationState/DTO/Surface/OutputChannelStateDTO.rs",

		Struct: "Struct",

		Reason: "Mountain-internal output-channel state; not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/ApplicationState/DTO/Extension/ProviderRegistrationDTO.rs",

		Struct: "Struct",

		Reason: "Mountain-internal provider registration record; not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/ApplicationState/Internal/ExtensionScanner/LoadFromCache/CachedEntry.rs",

		Struct: "Struct",

		Reason: "Mountain-internal extension-scanner cache entry; persisted locally, not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/ApplicationState/Internal/ExtensionScanner/LoadFromCache/CacheBlob.rs",

		Struct: "Struct",

		Reason: "Mountain-internal extension-scanner cache blob; persisted locally, not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/Environment/Interface/WebviewProvider/WebviewLifecycleState.rs",

		Struct: "Enum",

		Reason: "Mountain-internal webview lifecycle state machine; not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/Environment/Runtime/TestProvider/TestControllerState.rs",

		Struct: "Struct",

		Reason: "Mountain-internal test-controller state; not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/Binary/Host/SingleInstance/Lock/Record.rs",

		Struct: "Struct",

		Reason: "Mountain-internal single-instance lock record; persisted locally, not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/Binary/Build/Support/CertificateManager/CertificateInfo.rs",

		Struct: "Struct",

		Reason: "Mountain-internal TLS certificate metadata; not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Security/SecurityContext.rs",

		Struct: "Struct",

		Reason: "Mountain-internal IPC security context; not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Security/SecurityEvent.rs",

		Struct: "Struct",

		Reason: "Mountain-internal IPC security audit event; not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Security/SecurityEventType.rs",

		Struct: "Enum",

		Reason: "Mountain-internal IPC security event kind; not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Security/Role.rs",

		Struct: "Struct",

		Reason: "Mountain-internal IPC security role; not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Security/Permission.rs",

		Struct: "Struct",

		Reason: "Mountain-internal IPC security permission; not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/IPC/AdvancedFeatures/MessageCache.rs",

		Struct: "Struct",

		Reason: "Mountain-internal advanced-feature message cache; not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/IPC/AdvancedFeatures/CachedMessage.rs",

		Struct: "Struct",

		Reason: "Mountain-internal cached message record; not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/MountainSandboxConfiguration.rs",

		Struct: "Struct",

		Reason: "Mountain-internal sandbox configuration; not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/MountainSandboxConfiguration/Versions.rs",

		Struct: "Struct",

		Reason: "Mountain-internal sandbox version manifest; not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/MountainSandboxConfiguration/NLSConfiguration.rs",

		Struct: "Struct",

		Reason: "Mountain-internal sandbox NLS configuration; not a wire DTO.",
	},
	ManifestAllow {
		Path: "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/MountainSandboxConfiguration/ProductConfiguration.rs",

		Struct: "Struct",

		Reason: "Mountain-internal sandbox product configuration; not a wire DTO.",
	},
];

/// Validates one ManifestAllow row: Path is required.
pub fn Validate_ManifestAllow(Body: &ManifestAllow) -> Result<(), String> {
	if Body.Path.trim().is_empty() {
		return Err(String::from("DeriveDTOManifestAllow: Path is required"));
	}

	Ok(())
}

// Canonical DeriveDTOManifestAllow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ManifestAllowKind,
	"DeriveDTOManifestAllow",
	ManifestAllow,
	Columns = ["Path", "Struct", "Reason"],
	Validate = Validate_ManifestAllow
);

/// Canonical Container row for one ManifestAllow.
pub type ManifestAllowContainer = Carrier::Row<ManifestAllowKind>;

impl ManifestAllow {
	/// Wraps this ManifestAllow row as one canonical Container row.
	pub fn As_Container(&self) -> ManifestAllowContainer {
		ManifestAllowContainer::From_Body(
			format!("DeriveDTOManifestAllow:{}", self.Path),
			self.clone(),
		)
	}
}
