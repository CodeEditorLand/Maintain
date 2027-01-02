//! # CodegenSync::Sync::Registry::Carrier::Constants: carrier destinations, row markers and renderer identity
//!
//! ## Contract
//!
//! - `Schema index`: declares the twelve carrier destinations, their generated
//!   row marker lines, the shared pre-render renderer identity and the
//!   producer string; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each leaf owns its contract.

/// The Common IPC channel registry carrier (`DefineChannels!` rows).
pub const Channel_Destination: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs";

/// The Common IPC Sky event registry carrier (`DefineSkyEvents!` rows).
pub const SkyEvent_Destination: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/SkyEvent.rs";

/// The Common IPC channel priority carrier (High/Low arms).
pub const Priority_Destination: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/Channel/Priority/Priority.rs";

/// The Common IPC route alias carrier.
pub const Alias_Destination: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Alias.rs";

/// The Common IPC route predicate carrier.
pub const Predicate_Destination: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Predicate.rs";

/// The Common IPC route tier carrier.
pub const Tier_Destination: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Tier.rs";

/// The Common IPC route swallow carrier.
pub const Swallow_Destination: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Swallow.rs";

/// The Common IPC stock-channel carrier.
pub const StockChannel_Destination: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/StockChannel.rs";

/// The Common IPC disabled-wire carrier.
pub const DisabledWire_Destination: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/DisabledWire.rs";

/// The Common IPC pinned-prefix carrier.
pub const Pinned_Destination: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Pinned.rs";

/// The Mountain file command rows carrier.
pub const FileRows_Destination: &str =
	"Element/Mountain/Configuration/Source/IPC/CommandDescriptor/FileRows.rs";

/// The Mountain domain command rows carrier.
pub const DomainRows_Destination: &str =
	"Element/Mountain/Configuration/Source/IPC/CommandDescriptor/DomainRows.rs";

/// The generated row marker line of `Channel.rs`.
pub const Channel_Marker: &str =
	"\t// Generated from Common::IPC::Descriptor::Table by Maintain Codegen Sync; do not edit rows by hand.";

/// The generated row marker line of `SkyEvent.rs`.
pub const SkyEvent_Marker: &str =
	"\t// Generated from Common::IPC::Descriptor::Table by Maintain Codegen Sync; do not edit rows by hand.";

/// The generated row marker line of `Priority.rs`.
pub const Priority_Marker: &str =
	"\t\t// Generated from Common::IPC::Descriptor::Table::Channels() Priority; do not edit rows by hand.";

/// The generated row marker line of every `Channel/Route/*.rs` carrier.
pub const Route_Marker: &str =
	"// Generated from Common::IPC::Descriptor::Table::Routes() by Maintain Codegen Sync; do not edit rows by hand.";

/// The generated row marker line of `FileRows.rs` and `DomainRows.rs`.
pub const Commands_Marker: &str =
	"\t// Generated from Common::IPC::Descriptor::Table by Maintain Codegen Sync; do not edit rows by hand.";

/// The shared pre-render renderer identity of every carrier destination.
pub const Renderer: &str = "Codegen::Sync::Registry::Carrier::Render/1";

/// The producer string carried by every generated carrier banner.
pub const Producer: &str = "Maintain Codegen Sync";
