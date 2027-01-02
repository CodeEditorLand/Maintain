//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Classify: closed vocabulary mappings over manifest kinds, wires and surface members
//!
//! ## Contract
//!
//! - `EntryKind`: manifest entry prefix and kind -> surface kind and pattern.
//! - `ReplyClass`: response class of a manifest kind.
//! - `CodecOfWire`: codec identity of one transport wire.
//! - `CapabilityOfKind`: capability label of one surface kind.
//! - `TierOfKind`: build tier of one surface kind.
//! - `TierCapabilityOf`: route-tier capability governing one IPC wire, if any.
//! - `CapabilityOfSurfaceMember`: capability of a VSCodeAPI member from the
//!   FeatureCore capability owner.
//!
//! ## Limits
//!
//! - Internal mapping helpers; no per-kind or per-surface table is authored
//!   here.

#[path = "Classify/CapabilityOfKind.rs"]
pub mod CapabilityOfKind;

#[path = "Classify/CapabilityOfSurfaceMember.rs"]
pub mod CapabilityOfSurfaceMember;

#[path = "Classify/CodecOfWire.rs"]
pub mod CodecOfWire;

#[path = "Classify/EntryKind.rs"]
pub mod EntryKind;

#[path = "Classify/ReplyClass.rs"]
pub mod ReplyClass;

#[path = "Classify/TierCapabilityOf.rs"]
pub mod TierCapabilityOf;

#[path = "Classify/TierOfKind.rs"]
pub mod TierOfKind;
