//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Parse::AirServiceRPCs: parse the Air daemon gRPC service RPCs from the first-party proto
//!
//! ## Contract
//!
//! - `Fn(Proto_Path) -> Result<Vec<(String, String, String)>, String>`: returns
//!   `(RPC name, Request type, Response type)` in declaration order for every
//!   `rpc` inside `service AirService { ... }`, stripping a `stream` marker;
//!   refuses an unreadable proto or a service that declares no rpc.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Parse`; the
//!   parent module owns the shared contract.

/// Parse the Air daemon gRPC service RPCs from the first-party proto source.
///
/// Returns `(RPC name, Request type, Response type)` in declaration order for
/// every `rpc` inside `service AirService { ... }`; a streaming marker is
/// stripped from the message type name.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Proto_Path: &Path,
) -> Result<Vec<(String, String, String)>, String> {
	let Text = std::fs::read_to_string(Proto_Path).map_err(|Why| {
		format!("surface-descriptor: read {}: {Why}", Proto_Path.display())
	})?;

	let mut Out: Vec<(String, String, String)> = Vec::new();

	let mut Inside = false;

	for Line in Text.lines() {
		let Trimmed = Line.split("//").next().unwrap_or("").trim();

		if !Inside {
			if Trimmed.starts_with("service AirService") {
				Inside = true;
			}

			continue;
		}

		if Trimmed.starts_with('}') {
			break;
		}

		let Some(Rest) = Trimmed.strip_prefix("rpc ") else {
			continue;
		};

		let Some((Name, Tail)) = Rest.split_once('(') else {
			continue;
		};

		let Some((Request, After)) = Tail.split_once(')') else {
			continue;
		};

		let Some((_, Response_Tail)) = After.split_once("returns") else {
			continue;
		};

		let Some((Response_Inner, _)) = Response_Tail.split_once('(') else {
			continue;
		};

		let Some((Response, _)) = Response_Inner.split_once(')') else {
			continue;
		};

		let RPC = Name.trim().to_string();

		let Request_Type =
			Request.trim().trim_start_matches("stream ").trim().to_string();

		let Response_Type =
			Response.trim().trim_start_matches("stream ").trim().to_string();

		if RPC.is_empty() || Request_Type.is_empty() || Response_Type.is_empty()
		{
			continue;
		}

		Out.push((RPC, Request_Type, Response_Type));
	}

	if Out.is_empty() {
		return Err(format!(
			"surface-descriptor: {} declares no AirService rpc",
			Proto_Path.display()
		));
	}

	Ok(Out)
}

use std::path::Path;
