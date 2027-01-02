//! # Validate::Check::Boundary_Tokens: protocol handlers decode JSON through the shared boundary runtime
//!
//! ## Contract
//!
//! - First-party protocol handlers MUST decode JSON text through the shared
//!   boundary runtime (`Common::Target/Function/Boundary` in TypeScript,
//!   `Hosted::Boundary::Decode` in Rust), never raw `JSON.parse(` or
//!   `serde_json::from_str`/`from_slice`/`from_value`.
//! - Scanned roots: Cocoon `Protocol/{Reverse,Server,Relay,Drive}`,
//!   `Debug/Server`, `Configuration` and
//!   `Bootstrap/Implementation/Cocoon/Worker/Entry`; Wind `gRPCChannelClient`,
//!   `Transport/Codec` and `MistWebSocketTransport`; Sky `Sky/Bridge` and
//!   `RestBundle`; Rest `Rewrite/Polyfill`; Mountain
//!   `RPC/Cocoon/CocoonService/{Protocol,Handler}`, `IPC/ChannelServer`,
//!   `IPC/TauriIPCServer` and `Vine/Server`.
//! - A line carrying `Hosted::Boundary::Scan::AllowMarker` (`boundary-runtime`)
//!   is an intentional third-party bridge and is not reported.
//! - `Legacy_Files` ratchets the raw parse sites that are not DTO/protocol
//!   envelopes and existed when the gate landed, each with its recorded hit
//!   count and an explicit justification: one `Info` row reports the remaining
//!   count, a hit beyond the recorded count is an `Error` naming path, line and
//!   token, and a row whose file now has fewer hits than recorded is reported
//!   as `Info` (`legacy-raw-json-stale`) so the recorded count is lowered.
//!   Shrinking the allowlist is progress; migrating the listed files deletes
//!   their rows. Do not add rows to hide new protocol-handler parses.
//! - `MUST` report every new hit, not stop at the first.
//! - `MUST` be registered in `Validate::Registry::All`, which makes it run in
//!   `Maintain Validate` and in `Maintain Gate` through
//!   `Gate::Derivation::ValidationHarnessCheck`.
//!
//! ## Limits
//!
//! - Line-oriented scan (`Hosted::Boundary::Scan`), not an AST: a token inside
//!   a string literal on a code line is reported, and `//` inside a string
//!   literal truncates that line.
//! - Parse tokens only; producer encode tokens (`JSON.stringify(`,
//!   `serde_json::json!`) and hand-written DTO shape casts are not yet gated.

/// Existing raw parse files that are not DTO/protocol envelopes, each paired
/// with its recorded hit count and the explicit reason it is not migrated to
/// `DecodeBoundaryJSON`.
const Legacy_Files: &[(&str, usize, &str)] = &[
	(
		"Element/Sky/Source/Function/Sky/Bridge/InstallProgressTerminalWorkSpace/Function/ShellIntegration/NotifyShellOSC.ts",
		1,
		"OSC 633 `EnvJSON` terminal shell-integration payload decoded from an escape sequence, not a DTO or protocol envelope; it is terminal-owner data with its own escaping and the shell environment may carry arbitrary keys/values, so DecodeBoundaryJSON would change its semantics; the file is also concurrently owned by the readiness-policy lane, so the patch stays with the terminal owner",
	),
	(
		"Element/Sky/Source/Function/Sky/Bridge/InstallWebView.ts",
		4,
		"remaining webview message payloads use structured-clone semantics: two `JSON.stringify` round-trip clones that replace ArrayBuffer/typed-array views with placeholder references (JSON text is already guaranteed valid and may exceed the default byte cap), and two `JSON.parse(..., ArrayBufferReviver)` message decodes that revive ArrayBuffers (DecodeBoundaryJSON has no reviver and rejects ArrayBuffers/undefined optional fields); the `Webview.state` decode now goes through DecodeBoundaryJSON",
	),
];

/// TypeScript protocol-handler roots scanned for raw `JSON.parse(`.
const TS_Roots: &[&str] = &[
	"Element/Cocoon/Source/Protocol/Reverse",
	"Element/Cocoon/Source/Protocol/Server",
	"Element/Cocoon/Source/Protocol/Relay",
	"Element/Cocoon/Source/Protocol/Drive",
	"Element/Cocoon/Source/Debug/Server",
	"Element/Cocoon/Source/Configuration",
	"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Worker/Entry",
	"Element/Wind/Source/Service/gRPCChannelClient",
	"Element/Wind/Source/Transport/Codec",
	"Element/Wind/Source/Service/MistWebSocketTransport",
	"Element/Sky/Source/Function/Sky/Bridge",
	"Element/Sky/Source/Function/RestBundle",
	"Element/Rest/Configuration/Source/Rewrite/Polyfill",
];

/// TypeScript raw parse tokens banned in protocol handlers.
const TS_Tokens: &[&str] = &["JSON.parse("];

/// Rust protocol-handler roots scanned for raw `serde_json::from_*`.
const Rust_Roots: &[&str] = &[
	"Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol",
	"Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Handler",
	"Element/Mountain/Configuration/Source/IPC/ChannelServer",
	"Element/Mountain/Configuration/Source/IPC/TauriIPCServer",
	"Element/Mountain/Configuration/Source/Vine/Server",
];

/// Rust raw parse tokens banned in protocol handlers.
const Rust_Tokens: &[&str] = &[
	"serde_json::from_str",
	"serde_json::from_slice",
	"serde_json::from_value",
];

/// Directory names never descended into while scanning handler roots.
const Ignore_Directories: &[&str] = &[
	"node_modules",
	"Target",
	"target",
	"Generated",
	"generated",
	"Documentation",
	"dist",
	".git",
];

/// Report new raw JSON parse tokens in protocol handlers and ratchet legacy
/// ones.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("boundary-tokens");

	let mut New_Hits: Vec<String> = Vec::new();

	let mut Legacy_Counts: Vec<usize> = vec![0; Legacy_Files.len()];

	let mut Scanned: usize = 0;

	Collect(
		&Root,
		TS_Roots,
		&[".ts"],
		TS_Tokens,
		&mut New_Hits,
		&mut Legacy_Counts,
		&mut Scanned,
	);

	Collect(
		&Root,
		Rust_Roots,
		&[".rs"],
		Rust_Tokens,
		&mut New_Hits,
		&mut Legacy_Counts,
		&mut Scanned,
	);

	let Legacy_Hits: usize = Legacy_Counts.iter().sum();

	let Active_Legacy_Files: usize =
		Legacy_Counts.iter().filter(|Count| **Count > 0).count();

	if New_Hits.is_empty() {
		Out.Pass(
			"no-raw-json-in-protocol-handlers",

			&format!(
				"{Scanned} protocol handler file(s) scanned; 0 new raw JSON parse tokens ({Legacy_Hits} legacy ratcheted in {} file(s))",

				Active_Legacy_Files
			),
		);
	} else {
		for Hit in &New_Hits {
			Out.Error("no-raw-json-in-protocol-handlers", Hit);
		}
	}

	if Legacy_Hits > 0 {
		Out.Info(
			"legacy-raw-json",

			&format!(
				"{Legacy_Hits} raw JSON parse token(s) remain in {} legacy protocol file(s); migrate through the shared boundary runtime and delete the Legacy_Files row",

				Active_Legacy_Files
			),
		);
	}

	for (Index, (Path, Expected, _)) in Legacy_Files.iter().enumerate() {
		let Actual = Legacy_Counts[Index];

		if Actual < *Expected {
			Out.Info(
				"legacy-raw-json-stale",

				&format!(
					"{Path}: {Actual} raw JSON parse token(s) remain, below the recorded ratchet {Expected}; lower the recorded count to {Actual}"
				),
			);
		}
	}

	Out
}

/// Scan one family of handler roots for raw parse tokens.
fn Collect(
	Root: &std::path::Path,

	Roots: &[&str],

	Extensions: &[&str],

	Tokens: &[&str],

	New_Hits: &mut Vec<String>,

	Legacy_Counts: &mut Vec<usize>,

	Scanned: &mut usize,
) {
	let Walk_Options = Walk_Options {
		Extensions: Some(Extensions),

		Ignore_Directories,

		Ignore_File: None,

		Max_Bytes: None,
	};

	let mut Candidates: Vec<(String, std::path::PathBuf)> = Vec::new();

	for Base in Roots {
		for File in Walk(&Root.join(Base), &Walk_Options) {
			let Relative = Relative_To(Root, &File);

			if ::Boundary::Test_Path::Fn(&Relative) {
				continue;
			}

			Candidates.push((Relative, File));
		}
	}

	// Each file's read and token scan is independent; scan concurrently on the
	// shared Maintain pool and fold in walk order below so hit and ratchet
	// messages keep the exact sequential order.
	let Outcomes: Vec<Option<Vec<Hosted::Boundary::Scan::Hit>>> =
		::Runtime::Pool::Ordered::Fn::Fn(&Candidates, |(_, File)| {
			let Outcome = match Hosted::Scan::File::Text(File) {
				Ok(Text) => Some(Hosted::Boundary::Scan::Fn(&Text, Tokens)),

				Err(_) => None,
			};

			Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(Outcome)
		})
		.unwrap_or_else(|_| {
			Candidates
				.iter()
				.map(|(_, File)| {
					match Hosted::Scan::File::Text(File) {
						Ok(Text) => {
							Some(Hosted::Boundary::Scan::Fn(&Text, Tokens))
						},

						Err(_) => None,
					}
				})
				.collect()
		});

	for ((Relative, _), Outcome) in Candidates.into_iter().zip(Outcomes) {
		let Some(Hits) = Outcome else {
			continue;
		};

		*Scanned += 1;

		if Hits.is_empty() {
			continue;
		}

		if let Some(Index) = Legacy_Files
			.iter()
			.position(|(Path, ..)| *Path == Relative.as_str())
		{
			Legacy_Counts[Index] += Hits.len();

			let Expected = Legacy_Files[Index].1;

			for Hit in Hits.iter().skip(Expected) {
				New_Hits.push(format!(
					"{Relative}:{}: raw `{}` exceeds the recorded legacy ratchet of {Expected} hit(s) for this file; migrate through the shared boundary runtime",

					Hit.Line, Hit.Token
				));
			}

			continue;
		}

		for Hit in Hits {
			New_Hits.push(format!(
				"{Relative}:{}: raw `{}` in a protocol handler; decode through the shared boundary runtime (or mark an intentional third-party bridge line `boundary-runtime`)",

				Hit.Line, Hit.Token
			));
		}
	}
}

use ::ValidateModel::{
	Options,
	Report,
	Repository::{Relative_To, Walk, Walk_Options},
};
