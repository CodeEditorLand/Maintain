//! # DeriveReverse::Reverse::Sender::Patterns::Fn: Compile the scan patterns.
//!
//! ## Contract
//!
//! - `Method `Fn``: Compile the scan patterns.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Sender::Patterns`; the parent module
//!   owns the shared contract.

impl SenderPatterns {
	/// Compile the scan patterns.
	pub fn Fn() -> ErrorResultType<Self> {
		let Build = |Source: &str| -> ErrorResultType<Regex> {
			Hosted::Regex::Compile::Fn(Source).map_err(|Why| {
				RuntimeErrorEnum::Manifest(format!("reverse sender: {Why}"))
			})
		};

		Ok(Self {
			Prefilter: Build(
				r#"(?:SendNotification|SendRequest|ProxyCocoon|SendCocoonNotification|SendDocumentMetadata|Request_Method|Hierarchy::Request|Resolve::Fn|DispatchSideCarRequest|FallbackMethod|"fs\.|"\$treeView:)"#,
			)?,

			Send: Build(
				r"(?:SendNotificationToSideCar|SendRequestToSideCar|SendNotification::Fn|SendRequest::Fn|ProxyCocoon|SendRequest|SendNotification)\s*\(",
			)?,

			Helper: Build(
				r"(?:SendCocoonNotification|SendDocumentMetadata|SendTerminalProviderRequest)(?:::Fn)?\s*\(",
			)?,

			Language: Build(
				r"(?:Forward::Request_Method_With_Handle|Forward::Request_Method|Hierarchy::Request)(?:::Fn)?\s*\(",
			)?,

			Resolve: Build(r"Resolve::Fn(?:::Fn)?\s*\(")?,

			Format: Build(r"format!")?,

			Prefix: Build(r"(?:Target|IPCTarget)::Enum::([A-Za-z0-9_]+)")?,

			Literal: Build(r#"^"([^"]*)"$"#)?,

			Suffix: Build(r"\.(to_string|to_owned|clone|into)\(\)\s*$")?,

			Invoke: Build(
				r#""(\$(?:provide|prepare|resolveRenameLocation)[A-Za-z0-9]+)""#,
			)?,

			FS: Build(r#""fs\.[a-z][A-Za-z0-9]*""#)?,

			TreeView: Build(r#""(\$treeView:[A-Za-z]+)""#)?,
		})
	}
}

use regex::Regex;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Reverse::Sender::Patterns::SenderPatterns;
