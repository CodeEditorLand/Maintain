//! # Serve::Tests: parity tests for the Rust static browser host
//!
//! Ports `Element/Maintain/Test/BrowserHost.test.mjs` to the Rust owner and
//! adds MIME, traversal, method and page-fallback cases. These are static-only
//! until the build hold lifts: run with `cargo test -p Maintain --lib Serve`.

use std::{
	fs,
	io::{Read, Write},
	net::{Shutdown, TcpListener, TcpStream},
	path::{Path, PathBuf},
	sync::atomic::{AtomicUsize, Ordering},
};

use super::{
	Launcher,
	MIME,
	MapPath::{self, Base, Candidate},
	ParseArgument,
	Pathname,
	Server,
};

static Counter:AtomicUsize = AtomicUsize::new(0);

fn Create_Temporary() -> PathBuf {

	let Id = Counter.fetch_add(1, Ordering::SeqCst);

	let Path = std::env::temp_dir()
		.join(format!("land-browser-host-{}-{Id}", std::process::id()));

	let _ = fs::remove_dir_all(&Path);

	fs::create_dir_all(&Path).expect("create temporary root");

	Path
}

fn Write(Root:&Path, Relative:&str, Text:&str) {

	let At = Root.join(Relative);

	if let Some(Parent) = At.parent() {
		fs::create_dir_all(Parent).expect("create parent");
	}

	fs::write(At, Text).expect("write fixture");
}

fn Exchange(Root:&Path, Raw:&str) -> String {

	let Listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");

	let Address = Listener.local_addr().expect("listener address");

	let Request = Raw.to_string();

	let Client = std::thread::spawn(move || {
		let mut Stream = TcpStream::connect(Address).expect("connect");

		Stream.write_all(Request.as_bytes()).expect("write request");

		Stream.shutdown(Shutdown::Write).expect("shutdown write");

		let mut Response = String::new();

		Stream.read_to_string(&mut Response).expect("read response");

		Response
	});

	let (mut Stream, _) = Listener.accept().expect("accept");

	Server::Handle(&mut Stream, Root).expect("handle request");

	drop(Stream);

	Client.join().expect("join client")
}

#[test]
fn maps_the_root_and_the_compiled_worker_host() {

	assert_eq!(
		MapPath::Fn("/"),

		vec![Candidate {
			Base:Base::Host,
			Relative:String::from("index.html")
		}]
	);

	assert_eq!(
		MapPath::Fn(
			"/Static/Application/vs/workbench/api/worker/extensionHostWorkerMain.js"
		),

		vec![Candidate {
			Base:Base::Tree,
			Relative:String::from(
				"out/vs/workbench/api/worker/extensionHostWorkerMain.js"
			),
		}]
	);

	assert_eq!(
		MapPath::Fn(
			"/Static/Application/vs/workbench/services/extensions/worker/webWorkerExtensionHostIframe.html"
		),

		vec![Candidate {
			Base:Base::Tree,
			Relative:String::from(
				"out/vs/workbench/services/extensions/worker/webWorkerExtensionHostIframe.html"
			),
		}]
	);
}

#[test]
fn maps_rest_bundle_bundled_static_worker_runtime_and_rest_aliases() {

	assert_eq!(
		MapPath::Fn("/RestBundle/browser/workbench.entry.js"),

		vec![Candidate {
			Base:Base::Host,
			Relative:String::from("RestBundle/browser/workbench.entry.js"),
		}]
	);

	assert_eq!(
		MapPath::Fn("/Static/Bundled/browser/workbench-abc.js"),

		vec![Candidate {
			Base:Base::Host,
			Relative:String::from("Static/Bundled/browser/workbench-abc.js"),
		}]
	);

	assert_eq!(
		MapPath::Fn("/Worker.js"),

		vec![Candidate { Base:Base::Host, Relative:String::from("Worker.js") }]
	);

	assert_eq!(
		MapPath::Fn("/vs/code/browser/workbench/workbench.js"),

		vec![Candidate {
			Base:Base::Tree,
			Relative:String::from("out/vs/code/browser/workbench/workbench.js"),
		}]
	);

	assert!(MapPath::Fn("/serve.js").is_empty());

	assert!(MapPath::Fn("/Host/index.html").is_empty());

	assert!(
		MapPath::Fn("/out/vs/workbench/api/worker/extensionHostWorker.js")
			.is_empty()
	);

	assert!(MapPath::Fn("/rewrite/anything.json").is_empty());

	assert!(MapPath::Fn("/Serve/Maintain.exe").is_empty());

	assert_eq!(
		MapPath::Fn("/Static/Application/extensions/git/package.json"),

		vec![Candidate {
			Base:Base::Tree,
			Relative:String::from("extensions/git/package.json"),
		}]
	);

	assert_eq!(
		MapPath::Fn("/Static/Application/product.json"),

		vec![Candidate {
			Base:Base::Tree,
			Relative:String::from("product.json"),
		}]
	);

	assert_eq!(
		MapPath::Fn("/Static/node_modules/@xterm/xterm/package.json"),

		vec![Candidate {
			Base:Base::Tree,
			Relative:String::from("node_modules/@xterm/xterm/package.json"),
		}]
	);

	assert_eq!(
		MapPath::Fn("/Static/node_modules.asar/@xterm/xterm/package.json"),

		vec![Candidate {
			Base:Base::Tree,
			Relative:String::from(
				"node_modules.asar/@xterm/xterm/package.json"
			),
		}]
	);

	assert_eq!(
		MapPath::Fn("/Static/extensions/git/package.json"),

		vec![Candidate {
			Base:Base::Tree,
			Relative:String::from("extensions/git/package.json"),
		}]
	);

	assert_eq!(
		MapPath::Fn("/Static/extensions.manifest.json"),

		vec![Candidate {
			Base:Base::Tree,
			Relative:String::from("extensions.manifest.json"),
		}]
	);

	assert_eq!(
		MapPath::Fn("/Static/other.js"),

		vec![Candidate {
			Base:Base::Host,
			Relative:String::from("Static/other.js"),
		}]
	);

	assert_eq!(
		MapPath::Fn("/product.json"),

		vec![
			Candidate {
				Base:Base::Host,
				Relative:String::from("product.json"),
			},

			Candidate {
				Base:Base::Tree,
				Relative:String::from("product.json"),
			},
		]
	);

	assert_eq!(
		MapPath::Fn("/Browser"),

		vec![
			Candidate { Base:Base::Host, Relative:String::from("Browser") },

			Candidate { Base:Base::Tree, Relative:String::from("Browser") },
		]
	);

	assert_eq!(
		MapPath::Fn("/Static%2FApplication%2Fproduct.json"),

		vec![Candidate {
			Base:Base::Tree,
			Relative:String::from("product.json"),
		}]
	);

	assert!(MapPath::Fn("/bad%ZZ").is_empty());
}

#[test]
fn parses_host_and_port_and_ignores_rest_server_smoke_flags() {

	let Arguments:Vec<String> = [
		"--start-server",

		"--host",

		"127.0.0.1",

		"--port",

		"39481",

		"--without-connection-token",

		"--accept-server-license-terms",

		"--server-data-dir",

		"tmp",
	]
	.iter()
	.map(|Each| Each.to_string())
	.collect();

	let Options = ParseArgument::Fn(&Arguments);

	assert_eq!(Options.Host, "127.0.0.1");

	assert_eq!(Options.Port, 39481);

	let Options = ParseArgument::Fn(&[
		String::from("--host=0.0.0.0"),

		String::from("--port=8080"),
	]);

	assert_eq!(Options.Host, "0.0.0.0");

	assert_eq!(Options.Port, 8080);

	let Options = ParseArgument::Fn(&[]);

	assert_eq!(Options.Host, "127.0.0.1");

	assert_eq!(Options.Port, 3000);

	let Options = ParseArgument::Fn(&[
		String::from("-H"),

		String::from("localhost"),

		String::from("-p"),

		String::from("1234"),
	]);

	assert_eq!(Options.Host, "localhost");

	assert_eq!(Options.Port, 1234);

	let Options = ParseArgument::Fn(&[
		String::from("--port"),

		String::from("0"),

		String::from("--port=70000"),
	]);

	assert_eq!(Options.Port, 3000);
}

#[test]
fn media_types_match_the_browser_host_table() {

	for (Extension, Wanted) in [
		(".cjs", "text/javascript; charset=utf-8"),

		(".css", "text/css; charset=utf-8"),

		(".html", "text/html; charset=utf-8"),

		(".ico", "image/x-icon"),

		(".jpeg", "image/jpeg"),

		(".jpg", "image/jpeg"),

		(".js", "text/javascript; charset=utf-8"),

		(".json", "application/json; charset=utf-8"),

		(".map", "application/json; charset=utf-8"),

		(".mjs", "text/javascript; charset=utf-8"),

		(".png", "image/png"),

		(".svg", "image/svg+xml"),

		(".ttf", "font/ttf"),

		(".txt", "text/plain; charset=utf-8"),

		(".wasm", "application/wasm"),

		(".woff", "font/woff"),

		(".woff2", "font/woff2"),

		(".xml", "application/xml; charset=utf-8"),
	] {
		assert_eq!(MIME::Resolve_Media_Type(Extension), Wanted, "{Extension}");
	}

	assert_eq!(
		MIME::Resolve_Media_Type(".unknown"),

		"application/octet-stream"
	);

	assert_eq!(
		MIME::Resolve_Media_Type(".JS"),

		"text/javascript; charset=utf-8"
	);
}

#[test]
fn stages_the_launcher_and_the_internal_binary() {

	let Root = Create_Temporary();

	let Source = Root.join("Maintain.exe");

	fs::write(&Source, "binary-fixture").expect("write fixture binary");

	let Tree = Root.join("Tree");

	fs::create_dir_all(&Tree).expect("create tree");

	let Serve = Launcher::Stage(&Tree, &Source).expect("stage launcher");

	assert_eq!(Serve, Tree.join("serve.js"));

	let Text = fs::read_to_string(&Serve).expect("read launcher");

	assert!(Text.contains("\"Serve\""));

	assert!(Text.contains("\"Serve\""));

	assert!(Text.contains("\"--Root\""));

	assert_eq!(
		fs::read(Tree.join("Serve").join("Maintain.exe"))
			.expect("read staged binary"),

		b"binary-fixture"
	);

	assert!(MapPath::Fn("/Serve/Maintain.exe").is_empty());

	let _ = fs::remove_dir_all(&Root);
}

#[test]
fn extracts_pathnames_and_extensions() {

	assert_eq!(Pathname::Fn("/").as_deref(), Some("/"));

	assert_eq!(
		Pathname::Fn("/Static/Application/../product.json?x=1").as_deref(),

		Some("/Static/product.json")
	);

	assert_eq!(
		Pathname::Fn("http://127.0.0.1:3000/RestBundle/browser/x.js?y")
			.as_deref(),

		Some("/RestBundle/browser/x.js")
	);

	assert_eq!(
		Pathname::Fn("/Static/Application/vs/a.js#fragment").as_deref(),

		Some("/Static/Application/vs/a.js")
	);

	assert_eq!(Pathname::Find_Extension("/a/b.js"), Some(".js"));

	assert_eq!(Pathname::Find_Extension("/a/b."), Some("."));

	assert_eq!(Pathname::Find_Extension("/a/.hidden"), None);

	assert_eq!(Pathname::Find_Extension("/a/.."), None);

	assert_eq!(Pathname::Find_Extension("/a/b/c"), None);

	assert!(Pathname::Has_Extension("/a/b.js"));
}

#[test]
fn serves_the_sky_page_bundle_worker_head_and_missing() {

	let Root = Create_Temporary();

	Write(&Root, "Host/index.html", "<!doctype html><title>Land</title>");

	Write(&Root, "Host/RestBundle/browser/workbench.entry.js", "export {};");

	Write(
		&Root,

		"out/vs/workbench/api/worker/extensionHostWorkerMain.js",

		"export {};",
	);

	Write(
		&Root,

		"Host/Browser/index.html",

		"<!doctype html><title>Browser</title>",
	);

	Write(&Root, "Host/Static/Bundled/browser/chunk.js", "export {};");

	Write(&Root, "product.json", "{\"nameShort\":\"Land\"}");

	let Page = Exchange(
		&Root,

		"GET / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
	);

	assert!(Page.starts_with("HTTP/1.1 200 OK"), "{Page}");

	assert!(Page.contains("Content-Type: text/html; charset=utf-8"), "{Page}");

	assert!(Page.contains("<title>Land</title>"), "{Page}");

	let Bundle = Exchange(
		&Root,

		"GET /RestBundle/browser/workbench.entry.js HTTP/1.1\r\nHost: localhost\r\n\r\n",
	);

	assert!(Bundle.starts_with("HTTP/1.1 200 OK"), "{Bundle}");

	assert!(
		Bundle.contains("Content-Type: text/javascript; charset=utf-8"),

		"{Bundle}"
	);

	assert!(Bundle.ends_with("export {};"), "{Bundle}");

	let Worker = Exchange(
		&Root,

		"GET /Static/Application/vs/workbench/api/worker/extensionHostWorkerMain.js HTTP/1.1\r\nHost: localhost\r\n\r\n",
	);

	assert!(Worker.starts_with("HTTP/1.1 200 OK"), "{Worker}");

	assert!(Worker.ends_with("export {};"), "{Worker}");

	let Length = fs::metadata(Root.join("Host/index.html"))
		.expect("page metadata")
		.len();

	let Head = Exchange(&Root, "HEAD / HTTP/1.1\r\nHost: localhost\r\n\r\n");

	assert!(Head.starts_with("HTTP/1.1 200 OK"), "{Head}");

	assert!(Head.ends_with("\r\n\r\n"), "{Head}");

	assert!(Head.contains(&format!("Content-Length: {Length}")), "{Head}");

	let Missing =
		Exchange(&Root, "GET /missing.js HTTP/1.1\r\nHost: localhost\r\n\r\n");

	assert!(Missing.starts_with("HTTP/1.1 404 Not Found"), "{Missing}");

	assert!(Missing.ends_with("Not Found"), "{Missing}");

	let Post = Exchange(
		&Root,

		"POST / HTTP/1.1\r\nHost: localhost\r\nContent-Length: 0\r\n\r\n",
	);

	assert!(Post.starts_with("HTTP/1.1 405 Method Not Allowed"), "{Post}");

	assert!(Post.contains("Allow: GET, HEAD"), "{Post}");

	let Bad = Exchange(&Root, "");

	assert!(Bad.starts_with("HTTP/1.1 400 Bad Request"), "{Bad}");

	let Page_Route =
		Exchange(&Root, "GET /Browser HTTP/1.1\r\nHost: localhost\r\n\r\n");

	assert!(Page_Route.starts_with("HTTP/1.1 200 OK"), "{Page_Route}");

	assert!(Page_Route.contains("<title>Browser</title>"), "{Page_Route}");

	// A literal `..` target is normalized by `Pathname` before mapping (the
	// Node URL parser does the same); the encoded form survives URL
	// normalization, is decoded by `MapPath`, and must be refused by `Resolve`.
	let Encoded_Traversal = Exchange(
		&Root,

		"GET /Static/Application/%2e%2e/%2e%2e/secret.txt HTTP/1.1\r\nHost: localhost\r\n\r\n",
	);

	assert!(
		Encoded_Traversal.starts_with("HTTP/1.1 404 Not Found"),

		"{Encoded_Traversal}"
	);

	let Internal = Exchange(
		&Root,

		"GET /Serve/Maintain.exe HTTP/1.1\r\nHost: localhost\r\n\r\n",
	);

	assert!(Internal.starts_with("HTTP/1.1 404 Not Found"), "{Internal}");

	let Host_Internal = Exchange(
		&Root,

		"GET /Host/index.html HTTP/1.1\r\nHost: localhost\r\n\r\n",
	);

	assert!(
		Host_Internal.starts_with("HTTP/1.1 404 Not Found"),

		"{Host_Internal}"
	);

	let Serve_Script =
		Exchange(&Root, "GET /serve.js HTTP/1.1\r\nHost: localhost\r\n\r\n");

	assert!(
		Serve_Script.starts_with("HTTP/1.1 404 Not Found"),

		"{Serve_Script}"
	);

	let _ = fs::remove_dir_all(&Root);
}
