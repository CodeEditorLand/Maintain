//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Classify::EntryKind: map a manifest entry prefix and kind to the surface kind and pattern
//!
//! ## Contract
//!
//! - `Fn(ID, Manifest_Kind) -> (Kind::Enum, Pattern::Enum)`: maps the manifest
//!   entry prefix (`IPC/`, `Handler/`, `SkyEvent/`, `Reverse/`,
//!   `Protocol/Dispatch/`) and kind to the closed surface kind and pattern.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Classify`; the
//!   parent module owns the shared contract.

/// Map a manifest entry prefix and kind to the surface kind and pattern.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	ID: &str,

	Manifest_Kind: Common::Transport::Manifest::Entry::Kind,
) -> (Kind::Enum, Pattern::Enum) {
	let PatternValue = match Manifest_Kind {
		Common::Transport::Manifest::Entry::Kind::Request
		| Common::Transport::Manifest::Entry::Kind::ChannelCall => {
			Pattern::Enum::RequestResponse
		},

		Common::Transport::Manifest::Entry::Kind::Notification => {
			Pattern::Enum::Notification
		},

		Common::Transport::Manifest::Entry::Kind::Event
		| Common::Transport::Manifest::Entry::Kind::ChannelEvent => {
			Pattern::Enum::Event
		},
	};

	if ID.starts_with("IPC/") {
		let PatternCommand = match Manifest_Kind {
			Common::Transport::Manifest::Entry::Kind::ChannelCall => {
				Pattern::Enum::Command
			},

			_ => PatternValue,
		};

		return (Kind::Enum::HostBoundaryIPC, PatternCommand);
	}

	if ID.starts_with("Handler/") {
		return (Kind::Enum::WorkbenchService, PatternValue);
	}

	if ID.starts_with("SkyEvent/") {
		return (Kind::Enum::Effect, Pattern::Enum::Event);
	}

	if ID.starts_with("Reverse/") {
		let ReversePattern = match Manifest_Kind {
			Common::Transport::Manifest::Entry::Kind::Event
			| Common::Transport::Manifest::Entry::Kind::ChannelEvent => {
				Pattern::Enum::Notification
			},

			_ => PatternValue,
		};

		return (Kind::Enum::ExternalProtocol, ReversePattern);
	}

	if ID.starts_with("Protocol/Dispatch/") {
		return (Kind::Enum::MainThreadProtocol, PatternValue);
	}

	(Kind::Enum::HostBoundaryIPC, PatternValue)
}

use Common::Surface::{Kind, Pattern};
