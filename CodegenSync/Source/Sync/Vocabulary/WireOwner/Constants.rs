//! # CodegenSync::Sync::Vocabulary::WireOwner::Constants: the dispatcher, tier defaults and producer paths

/// The Mountain IPC dispatcher whose `Compositional::Trigger!` rows own the
/// arms.
pub const Invoke: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs";

/// The FeatureCore capability registry directory that owns every `Tier*` default.
pub const TierDefaults: &str =
	"Element/Maintain/FeatureCore/Source/Registry";

/// The Mountain nativeHost router whose `Compositional::Lookup!` rows own the
/// routes.
pub const NativeHostRouter: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Router.rs";

/// The upstream nativeHost service interface whose methods own the wire set.
pub const NativeHostInterface: &str = "INativeHostService";

/// The GenericNotification dispatcher whose arms own notification result
/// signatures.
pub const GenericNotificationDispatcher: &str = "Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericNotification/Dispatcher.rs";

/// The Secrets effect constructor whose mutating arms own secret state changes.
pub const SecretsEffect: &str = "Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Secrets/CreateEffect.rs";

/// The generator address the rendered tables name.
pub const Producer: &str = "Element/Maintain/CodegenSync/Source/Sync.rs";
