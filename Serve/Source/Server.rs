//! # Serve::Server: the read-only static HTTP accept loop
//!
//! ## Contract
//!
//! - `Fn(Root, Host, Port) -> io::Result<()>`: binds `Host:Port` on the shared
//!   `Hosted::Execution` runtime, prints the
//!   `Browser host listening on http://<Host>:<Port>/` line, and accepts
//!   connections until the listener fails. Each connection is handled on the
//!   `Hosted::Execution::Spawn::Blocking` lane, so an idle preconnect socket
//!   cannot stall other requests.
//! - `Serve_Listener(Listener, Root) -> io::Result<()>`: accepts on an already
//!   bound listener on the current runtime.
//! - `Handle(Stream, Root) -> io::Result<()>`: answers one connection: 400 for
//!   a missing request line or malformed target, 405 for a method other than
//!   GET/HEAD, 404 when no candidate resolves, otherwise the mapped file.
//! - `Match_File(Root, Pathname) -> Option<PathBuf>`: tries every `MapPath`
//!   candidate in order, then the extensionless page fallback
//!   `Host/<clean>/index.html` and finally `Host/index.html`.
//!
//! ## Limits
//!
//! - Each response closes its connection (no keep-alive); the Node host kept
//!   connections alive.
//! - A listener error ends the loop; a single connection error is ignored.

use std::{
	net::TcpStream,
	path::{Path, PathBuf},
	sync::Arc,
};

use Hosted::Execution::{Lane::ExecutionLane as Lane, Runtime, Spawn};

use super::{
	MapPath::{self, Base, Candidate},
	Pathname,
	Request,
	Resolve,
	Response,
};

/// Bind `Host:Port` and serve `Root` until the listener fails.
pub fn Fn(Root: &Path, Host: &str, Port: u16) -> std::io::Result<()> {

	let Root = Root.to_path_buf();

	let Host = Host.to_string();

	Runtime::Block_On(async move { Serve_Async(Root, Host, Port).await })
}

async fn Serve_Async(
	Root: PathBuf,

	Host: String,

	Port: u16,
) -> std::io::Result<()> {

	let Listener = tokio::net::TcpListener::bind((Host.as_str(), Port)).await?;

	let Address = Listener.local_addr()?;

	println!("Browser host listening on http://{Host}:{}/", Address.port());

	Serve_Listener(Listener, Root).await
}

/// Accept connections from an already-bound listener until it fails.
pub async fn Serve_Listener(
	Listener: tokio::net::TcpListener,

	Root: PathBuf,
) -> std::io::Result<()> {

	let Root = Arc::new(Root);

	loop {
		let (Stream, _) = match Listener.accept().await {
			Ok(Pair) => Pair,

			Err(_) => continue,
		};

		let Ok(Stream) = Stream.into_std() else {
			continue;
		};

		let _ = Stream.set_nonblocking(false);

		let Root = Arc::clone(&Root);

		// The blocking lane owns admission; the dropped join handle detaches
		// the connection task, so the accept loop keeps serving.
		let _ = Spawn::Blocking(Lane::Normal, move || {
			let mut Stream = Stream;

			let _ = Handle(&mut Stream, Root.as_path());
		})
		.await;
	}
}

/// Answer one connection: GET/HEAD only, static file or 400/404/405.
pub fn Handle(Stream: &mut TcpStream, Root: &Path) -> std::io::Result<()> {

	let Some(Request) = Request::Read(Stream) else {
		return Response::Write_Status(
			Stream,

			400,

			"Bad Request",

			&[("Content-Type", "text/plain; charset=utf-8")],

			b"Bad Request",
		);
	};

	if Request.Method != "GET" && Request.Method != "HEAD" {
		return Response::Write_Status(
			Stream,

			405,

			"Method Not Allowed",

			&[
				("Allow", "GET, HEAD"),

				("Content-Type", "text/plain; charset=utf-8"),
			],

			b"Method Not Allowed",
		);
	}

	let Some(Pathname) = Pathname::Fn(&Request.Target) else {
		return Response::Write_Status(
			Stream,

			400,

			"Bad Request",

			&[("Content-Type", "text/plain; charset=utf-8")],

			b"Bad Request",
		);
	};

	let Some(File) = Match_File(Root, &Pathname) else {
		return Response::Write_Status(
			Stream,

			404,

			"Not Found",

			&[("Content-Type", "text/plain; charset=utf-8")],

			b"Not Found",
		);
	};

	Response::Write_File(Stream, &File, &Request.Method)
}

/// Resolve the mapped candidates, then the extensionless page fallback.
pub fn Match_File(Root: &Path, Pathname: &str) -> Option<PathBuf> {

	for Each in MapPath::Fn(Pathname) {
		if let Some(File) = Resolve::Fn(Root, &Each) {
			return Some(File);
		}
	}

	if Pathname::Has_Extension(Pathname) {
		return None;
	}

	let Clean = Pathname.trim_matches('/');

	if !Clean.is_empty() {
		if let Some(File) = Resolve::Fn(
			Root,

			&Candidate {
				Base: Base::Host,

				Relative: format!("{Clean}/index.html"),
			},
		) {
			return Some(File);
		}
	}

	let Index =
		Candidate { Base: Base::Host, Relative: String::from("index.html") };

	Resolve::Fn(Root, &Index)
}
