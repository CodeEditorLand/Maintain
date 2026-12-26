//! # Derive::Reverse::Sender::Scan::Markers: the reverse send helper names that mark a file as a sender file.
//!
//! ## Contract
//!
//! - `Const`: the reverse send helper names that mark a file as a sender file
//!   for the literal witness scan.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Sender::Scan`; the parent module owns the
//!   shared contract.

/// The reverse send helper names that mark a file as a sender file for the
/// literal witness scan.
pub(crate) const Const:&[&str] = &[
	"SendNotificationToSideCar",

	"SendRequestToSideCar",

	"SendNotification::Fn",

	"SendRequest::Fn",

	"SendNotification",

	"SendRequest",

	"ProxyCocoon",

	"SendCocoonNotification",

	"SendDocumentMetadata",

	"SendTerminalProviderRequest",

	"Forward::Request_Method",

	"Forward::Request_Method_With_Handle",

	"Hierarchy::Request",

	"Resolve::Fn",

	"FallbackMethod",

	"DispatchSideCarRequest",
];
