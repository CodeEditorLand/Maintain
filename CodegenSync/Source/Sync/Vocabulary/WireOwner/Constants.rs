//! # CodegenSync::Sync::Vocabulary::WireOwner::Constants: the dispatcher, tier baseline and producer paths

/// The Mountain IPC dispatcher whose `Compositional::Trigger!` rows own the arms.
pub const Invoke:&str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs";

/// The compile-time tier baseline directory (`Tier*.rs` default values).
pub const TierBaseline:&str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Tier/Baseline";

/// The Mountain nativeHost router whose `Compositional::Lookup!` rows own the routes.
pub const NativeHostRouter:&str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Router.rs";

/// The upstream nativeHost service interface whose methods own the wire set.
pub const NativeHostInterface:&str = "INativeHostService";

/// The generator address the rendered tables name.
pub const Producer:&str = "Element/Maintain/CodegenSync/Source/Sync.rs";
