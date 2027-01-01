//! # CodegenProtocol::Protocol::Constants: the protocol generator locations and identity
//!
//! ## Contract
//!
//! - `Facts`: the protocol fact input label.
//! - `Mountain_Target`, `Vine_RPC_Target`, `Vine_Module_Target` and
//!   `Vine_Proto_Target`: the generated output paths relative to the Land root.
//! - `Producer` and `Provenance`: the provenance banner producer and
//!   derived-row provenance of `Maintain.Codegen.Protocol`.
//!
//! ## Limits
//!
//! - Literal labels only; the generator owns every read and write.

/// The upstream protocol fact input label.
pub const Facts: &str = "Target/Knowledge.redb#Upstream.VSCodeProtocol";

/// Mountain's generated RPC handler table path.
pub const Mountain_Target: &str =
	"Element/Mountain/Configuration/Generated/Surface/RPC.rs";

/// Vine's generated RPC handler table path.
pub const Vine_RPC_Target: &str = "Element/Vine/Configuration/Generated/RPC.rs";

/// Vine's generated module index path.
pub const Vine_Module_Target: &str =
	"Element/Vine/Configuration/Generated/Module.rs";

/// Vine's generated proto path.
pub const Vine_Proto_Target: &str =
	"Element/Vine/Configuration/Generated/Protocol.proto";

/// The provenance banner producer stamped on every generated protocol file.
pub const Producer: &str = "Maintain Codegen Protocol";

/// The derived-row provenance of the protocol rows.
pub const Provenance: &str = "Maintain.Codegen.Protocol";
