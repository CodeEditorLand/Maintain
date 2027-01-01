//! # Serve::Response: write one static HTTP response
//!
//! ## Contract
//!
//! - `Write_Status(Stream, Code, Reason, Headers, Body) -> io::Result<()>`:
//!   writes one complete `HTTP/1.1` response with `Connection: close` and the
//!   body length, then closes the stream when the caller drops it.
//! - `Write_File(Stream, Path, Method) -> io::Result<()>`: writes a `200 OK`
//!   for one regular file with `Cache-Control: no-cache`, `Content-Length`, the
//!   media type from `Serve::MIME::Resolve_Media_Type_For_Path`, and the file
//!   bytes for GET; HEAD writes the headers only.
//!
//! ## Limits
//!
//! - Does not set a `Date` header (the Node host did) and does not support
//!   range requests or conditional requests.
//! - A read error after the headers were sent closes the connection without a
//!   second status, matching the Node host's stream destroy on error.

use std::{io::Write, net::TcpStream, path::Path};

/// Write a complete response with a status, optional headers and a body.
pub fn Write_Status(
	Stream: &mut TcpStream,

	Code: u16,

	Reason: &str,

	Headers: &[(&str, &str)],

	Body: &[u8],
) -> std::io::Result<()> {

	let mut Head = format!(
		"HTTP/1.1 {Code} {Reason}\r\nConnection: close\r\nContent-Length: {}\r\n",

		Body.len()
	);

	for (Name, Value) in Headers {
		let _ = write!(Head, "{Name}: {Value}\r\n");
	}

	Head.push_str("\r\n");

	Stream.write_all(Head.as_bytes())?;

	Stream.write_all(Body)?;

	Stream.flush()
}

/// Write a 200 response for one file; `HEAD` writes the headers only.
pub fn Write_File(
	Stream: &mut TcpStream,

	Path: &Path,

	Method: &str,
) -> std::io::Result<()> {

	let Size = std::fs::metadata(Path)?.len();

	let Content_Type = super::MIME::Resolve_Media_Type_For_Path(Path);

	Stream.write_all(format!(
		"HTTP/1.1 200 OK\r\nCache-Control: no-cache\r\nContent-Length: {Size}\r\nContent-Type: {Content_Type}\r\nConnection: close\r\n\r\n"
	).as_bytes())?;

	if Method == "HEAD" {
		return Stream.flush();
	}

	let mut File = std::fs::File::open(Path)?;

	std::io::copy(&mut File, Stream)?;

	Stream.flush()
}

use std::fmt::Write as _;
