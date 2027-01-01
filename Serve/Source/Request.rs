//! # Serve::Request: read one HTTP request line from a connection
//!
//! ## Contract
//!
//! - `Read(Stream) -> Option<Request>`: reads until the end of the header block
//!   (`\r\n\r\n`) or EOF, bounded to 64 KiB, and returns the method and request
//!   target of the first request line. `None` means the connection carried no
//!   parseable request line (the server answers 400).
//!
//! ## Limits
//!
//! - Reads the request line only; headers and bodies are ignored because the
//!   static host accepts GET and HEAD without a body and closes the connection
//!   after one response.

/// Validates one Request row: Method is required.
pub fn Validate_Request(Body: &Request) -> Result<(), String> {

	if Body.Method.trim().is_empty() {
		return Err(String::from("ServeRequest: Method is required"));
	}

	Ok(())
}

// Canonical ServeRequest Container kind (`Body = Request`).
Carrier::Define_Container_Kind!(
	RequestKind,

	"ServeRequest",

	Request,

	Columns = ["Method", "Target"],

	Validate = Validate_Request
);

/// Canonical Container row for one Request.
pub type RequestContainer = Carrier::Row<RequestKind>;

impl Request {

	/// Wraps this Request row as one canonical Container row.
	pub fn As_Container(&self) -> RequestContainer {
		RequestContainer::From_Body(
			format!("ServeRequest:{}", self.Method),

			self.clone(),
		)
	}
}

use std::{io::Read, net::TcpStream};

/// The method and request target of one HTTP request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Request {

	pub Method: String,

	pub Target: String,
}

/// Read the request line; `None` when no request line can be parsed.
pub fn Read(Stream: &mut TcpStream) -> Option<Request> {

	let mut Buffer: Vec<u8> = Vec::new();

	let mut Chunk = [0_u8; 2048];

	loop {
		let Count = Stream.read(&mut Chunk).ok()?;

		if Count == 0 {
			break;
		}

		Buffer.extend_from_slice(&Chunk[..Count]);

		if Buffer.windows(4).any(|Each| Each == b"\r\n\r\n") {
			break;
		}

		if Buffer.len() > 65_536 {
			return None;
		}
	}

	if Buffer.is_empty() {
		return None;
	}

	let Text = String::from_utf8_lossy(&Buffer);

	let Line = Text.lines().next()?;

	let mut Parts = Line.split_whitespace();

	let Method = Parts.next()?.to_string();

	let Target = match Parts.next() {
		Some(Target) => Target.to_string(),

		None => String::from("/"),
	};

	Some(Request { Method, Target })
}
