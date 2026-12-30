//! # Validate::Check::Port_Channel_Literals: fixed ports and canonical channel wires come from generated owners
//!
//! ## Contract
//!
//! - First-party production source MUST NOT repeat a fixed endpoint port or a
//!   canonical channel wire as a raw literal. Ports come from
//!   `Common::Endpoint::Table` / `Common::Generated::Endpoint`; channels come
//!   from `Common::IPC::Channel` / `Common::IPC::SkyEvent` and their generated
//!   Wind TypeScript mirrors.
//! - Banned port literals: `50050`, `50051`, `50052`, `50053`, `5051`, `5052`,
//!   `9222`, matched as standalone numeric tokens on code lines (so
//!   `"127.0.0.1:50051"` and `ws://127.0.0.1:5051` are reported).
//! - Banned channel tokens: the raw `cocoon:` prefix and the nine `sky://`
//!   wires registered in `SkyEvent.rs` (`chat/*` x6,
//!   `language/computeFullSyntaxHighlighting`, `language/tokensAtPosition`,
//!   `tunnel/provider-changed`), reported once per line per token.
//! - The authored owner tables (`Common/Endpoint/Table.rs`,
//!   `Common/Workbench/IPC/Channel.rs`, `Common/Workbench/IPC/SkyEvent.rs`),
//!   the generated Wind mirrors
//!   (`Wind/Source/IPC/{Channel,Channel.Constants,Channel.Table,SkyEvent}.ts`)
//!   and this validator are excluded.
//! - Scanned roots: `Element` and `Substrate`. Test trees (`Test`, `tests`,
//!   `TrackTest`), inline `#[cfg(test)]` Rust items, fixtures, generated
//!   output, documentation, build outputs and vendored code are excluded.
//! - Line-oriented lexer: strips `//` line comments and `/* */` block comments
//!   while respecting `"`, `` ` `` and `'` string quotes. Tokens inside string
//!   literals on code lines count; comment-only mentions do not.
//! - Removal-only baseline: `Legacy` rows are `(Path, Max_Hits,
//!   Justification)`.
//!   - A current hit in a file absent from `Legacy` is an `Error`.
//!   - A file with more current hits than its row's `Max_Hits` is an `Error`
//!     for every hit beyond the allowance, so a legacy file cannot absorb new
//!     literals.
//!   - A file with fewer hits than its row is `Info` debt reduction; a row with
//!     no current hits is `Info` to delete. Shrinking is progress; never add
//!     rows to hide new literals.
//! - `MUST` report every new hit, not stop at the first.
//! - `MUST` be registered in `Validate::Registry::All`, which makes it run in
//!   `Maintain Validate` and in `Maintain Gate` through
//!   `Gate::Derivation::Validation_HarnessCheck`.
//!
//! ## Limits
//!
//! - Not an AST: `'` lifetimes in Rust can start a quote scan on the same line;
//!   block comments are not nested; dynamic templates containing `{}` do not
//!   match a literal wire token.
//! - Inline test ranges are parsed with `syn` through
//!   `Shared_Framework::Test_Item_Ranges`; a Rust file that does not parse has
//!   no ranges, so its inline test hits are not skipped.
//! - DOM `cel:`/`land:` CustomEvent relays and legacy `sky://` literals outside
//!   the nine registered rows stay explicit and are not gated here; extend
//!   `Channel_Tokens` only when their owner table exists.

/// Fixed endpoint port literals owned by `Common::Endpoint::Table`.
const Ports:&[&str] =
	&["50050", "50051", "50052", "50053", "5051", "5052", "9222"];

/// Canonical channel tokens owned by `Common::IPC::Channel` / `SkyEvent`.
const Channel_Tokens:&[&str] = &[
	"cocoon:",
	"sky://chat/agent-registered",
	"sky://chat/agent-updated",
	"sky://chat/agent-unregistered",
	"sky://chat/anchor-resolve",
	"sky://chat/progress",
	"sky://chat/progress-complete",
	"sky://language/computeFullSyntaxHighlighting",
	"sky://language/tokensAtPosition",
	"sky://tunnel/provider-changed",
];

/// Authored owner tables and generated mirrors that legitimately carry the
/// literals; this validator itself lists the banned tokens.
const Owner_Files:&[&str] = &[
	"Element/Common/Configuration/Source/Endpoint/Table.rs",
	"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
	"Element/Common/Configuration/Source/Workbench/IPC/SkyEvent.rs",
	"Element/Wind/Source/IPC/Channel.ts",
	"Element/Wind/Source/IPC/Channel.Constants.ts",
	"Element/Wind/Source/IPC/Channel.Table.ts",
	"Element/Wind/Source/IPC/SkyEvent.ts",
	"Element/Maintain/Configuration/Source/Validate/Check/Port_Channel_Literals.rs",
];

/// First-party roots scanned for raw literals.
const Roots:&[&str] = &["Element", "Substrate"];

/// Source suffixes scanned.
const Extensions:&[&str] = &[".rs", ".ts", ".tsx", ".mts", ".cts"];

/// Directory names never descended into while scanning.
const Ignore_Directories:&[&str] = &[
	"Target",
	"target",
	"node_modules",
	"Generated",
	"generated",
	"Documentation",
	"Test",
	"tests",
	"TrackTest",
	"dist",
	"fixtures",
	"fixture",
	"testdata",
	"vendor",
	"vendored",
	"third_party",
	"coverage",
	".git",
];

/// Existing raw literal files that are not migrated yet, each with the maximum
/// allowed hit count and the explicit reason it remains. Removal-only: shrink
/// or delete rows as files migrate; never add a row for a new site.
const Legacy:&[(&str, usize, &str)] = &[
	(
		"Element/Cocoon/Source/Debug/Server/Function/HandleRequest.ts",
		1,
		"Cocoon debug server diagnostic/label mentioning cocoon: request channel",
	),
	(
		"Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs",
		1,
		"Maintain/Common generator or telemetry-schema source text mentioning cocoon: channel names; owner-side template/schema text",
	),
	(
		"Element/Maintain/Configuration/Source/Build/Driver/CLI/Compile/Compile_Cocoon.rs",
		2,
		"Maintain/Common generator or telemetry-schema source text mentioning cocoon: channel names; owner-side template/schema text",
	),
	(
		"Element/Maintain/Configuration/Source/StateAuthority.rs",
		1,
		"Maintain/Common generator or telemetry-schema source text mentioning cocoon: channel names; owner-side template/schema text",
	),
	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Cocoon/ExtensionHostMessage.rs",
		2,
		"Mountain Cocoon bridge diagnostic/log messages naming the canonical cocoon: channel; not a wire value",
	),
	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Cocoon/Notify.rs",
		3,
		"Mountain Cocoon bridge diagnostic/log messages naming the canonical cocoon: channel; not a wire value",
	),
	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Cocoon/Request.rs",
		3,
		"Mountain Cocoon bridge diagnostic/log messages naming the canonical cocoon: channel; not a wire value",
	),
	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/ExtensionHost/ExtensionHostRouter/route.rs",
		1,
		"Mountain Cocoon bridge diagnostic/log messages naming the canonical cocoon: channel; not a wire value",
	),
	(
		"Element/Mountain/Configuration/Source/Vine/Server/MountainVinegRPCService/MountainVinegRPCService/Impl/ImplMountainService.rs",
		2,
		"dynamic format!(\"cocoon:{}\", Method) log/event template; not a fixed wire literal",
	),
	(
		"Element/Rest/Configuration/Source/Rewrite/Program/Payload/CELExposeAccessor.ts",
		1,
		"Rest CELExposeAccessor producer template text; the producer owns the published bag keys, not a generated consumer",
	),
	(
		"Element/Wind/Source/Registry/Tiles/Value/WindTiles.ts",
		1,
		"Wind tile diagnostic description string mentioning cocoon:request; not a channel wire",
	),
	(
		"Substrate/Store/Source/Foundation/Vocabulary.rs",
		1,
		"Store vocabulary authored source row naming the canonical cocoon channel; owner-side vocabulary",
	),
];

/// Report new raw port/channel literals and ratchet legacy ones.
pub fn Run(Options:&Options::Struct) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("port-channel-literals");

	let mut New_Hits:Vec<String> = Vec::new();

	let mut Shrink_Notes:Vec<String> = Vec::new();

	let mut Matched:BBTreeSet<String> = BBTreeSet::new();

	let mut Legacy_Hits:usize = 0;

	let mut Scanned_Files:usize = 0;

	let mut Candidates:Vec<(String, std::path::PathBuf)> = Vec::new();

	for Base in Roots {
		let Walk_Options = Walk_Options {
			Extensions:Some(Extensions),

			Ignore_Directories,

			Ignore_File:Some({
				let Eliminated:&dyn Fn(&str) -> bool = &Ignored_File;

				Eliminated
			}),

			Max_Bytes:None,
		};

		for File in Walk(&Root.join(Base), &Walk_Options) {
			let Relative = Relative_To(&Root, &File);

			if Owner_Files.iter().any(|Each| *Each == Relative.as_str()) {
				continue;
			}

			Candidates.push((Relative, File));
		}
	}

	// Each file's read and token scan is independent; scan concurrently on the
	// shared Maintain pool and fold in walk order below so scanned counts,
	// legacy ratchet notes and new-hit rows keep the exact sequential order.
	let Scans:Vec<Option<Vec<(usize, String)>>> =
		::Runtime::Pool::Ordered::Fn::Fn(&Candidates, |(Relative, File)| {
			let Hits = match std::fs::read_to_string(File) {
				Ok(Text) => {
					let mut Hits = Collect(&Text);

					if Relative.ends_with(".rs") {
						let Test_Ranges =
							crate::Validate::Check::Shared_Framework::Test_Item_Ranges(
								&Text,
							);

						Hits.retain(|(Line, _)| {
							!Test_Ranges.iter().any(|(Start, End)| {
								*Line >= *Start && *Line <= *End
							})
						});
					}

					Some(Hits)
				},

				Err(_) => None,
			};

			Ok::<_, ::Generator::Runtime::Error::Enum>(Hits)
		})
		.unwrap_or_else(|_| {
			Candidates
				.iter()
				.map(|(Relative, File)| match std::fs::read_to_string(File) {
					Ok(Text) => {
						let mut Hits = Collect(&Text);

						if Relative.ends_with(".rs") {
							let Test_Ranges =
								crate::Validate::Check::Shared_Framework::Test_Item_Ranges(
									&Text,
								);

							Hits.retain(|(Line, _)| {
								!Test_Ranges.iter().any(|(Start, End)| {
									*Line >= *Start && *Line <= *End
								})
							});
						}

						Some(Hits)
					},

					Err(_) => None,
				})
				.collect()
		});

	for ((Relative, _), Scan) in Candidates.into_iter().zip(Scans) {
		let Some(Hits) = Scan else {
			continue;
		};

		Scanned_Files += 1;

		if Hits.is_empty() {
			continue;
		}

		match Legacy.iter().find(|(Path, ..)| *Path == Relative.as_str()) {
			Some((_, Max, _)) => {
				Matched.insert(Relative.clone());

				Legacy_Hits += Hits.len().min(*Max);

				if Hits.len() > *Max {
					for (Line, Token) in Hits.iter().skip(*Max) {
						New_Hits.push(format!(
							"{Relative}:{Line}: raw `{Token}` beyond the legacy allowance of {Max}; use the generated endpoint or channel constant"
						));
					}
				} else if Hits.len() < *Max {
					Shrink_Notes.push(format!(
						"{Relative}: {} -> {} hit(s); lower or delete its Legacy row",
						Max,
						Hits.len()
					));
				}
			},

			None => {
				for (Line, Token) in &Hits {
					New_Hits.push(format!(
						"{Relative}:{Line}: raw `{Token}`; use the generated endpoint or channel constant (or add a justified Legacy row only for a non-migratable site)"
					));
				}
			},
		}
	}
	for (Path, ..) in Legacy {
		if !Matched.contains(*Path) {
			Shrink_Notes.push(format!(
				"{Path}: Legacy row has no current hit; delete it"
			));
		}
	}

	if New_Hits.is_empty() {
		Out.Pass(
			"no-raw-port-channel-literals",

			&format!(
				"{Scanned_Files} production source file(s) scanned; 0 new fixed-endpoint port or canonical channel literals ({Legacy_Hits} legacy ratcheted in {} baseline file(s))",

				Legacy.len()
			),
		);
	} else {
		for Hit in &New_Hits {
			Out.Error("no-raw-port-channel-literals", Hit);
		}
	}

	if Legacy_Hits > 0 {
		Out.Info(
			"legacy-port-channel-literals",

			&format!(
				"{Legacy_Hits} raw fixed-endpoint port or canonical channel literal(s) remain in {} baseline file(s); migrate to the generated owner and shrink the Legacy row",

				Matched.len()
			),
		);
	}

	if !Shrink_Notes.is_empty() {
		Out.Info(
			"shrink-port-channel-baseline",
			&format!(
				"{} baseline row(s) can shrink or be deleted: {}",
				Shrink_Notes.len(),
				Shrink_Notes.join("; ")
			),
		);
	}

	Out
}

/// Collect every raw port/channel hit as `(1-based line, token)`.
fn Collect(Text:&str) -> Vec<(usize, String)> {
	let mut Hits:Vec<(usize, String)> = Vec::new();

	let mut In_Block = false;

	for (Index, Raw) in Text.lines().enumerate() {
		let Code = Code_Text(Raw, &mut In_Block);

		for Port in Ports.iter().copied() {
			let mut From = 0usize;

			while let Some(Offset) = Code[From..].find(Port) {
				let At = From + Offset;

				From = At + Port.len();

				let Before = if At == 0 {
					None
				} else {
					Code.as_bytes().get(At - 1).copied()
				};

				let After = Code.as_bytes().get(At + Port.len()).copied();

				let Word = |Each:Option<u8>| {
					Each.is_some_and(|Byte| {
						Byte.is_ascii_alphanumeric()
							|| Byte == b'_'
							|| Byte == b'.'
					})
				};

				if Word(Before) || Word(After) {
					continue;
				}

				Hits.push((Index + 1, format!("port `{Port}`")));
			}
		}

		for Token in Channel_Tokens.iter().copied() {
			if Code.contains(Token) {
				Hits.push((Index + 1, format!("channel `{Token}`")));
			}
		}
	}

	Hits
}

/// Strip `//` and `/* */` comments from one line while keeping string
/// literals, so a token inside a string counts and a comment mention does not.
fn Code_Text(Line:&str, In_Block:&mut bool) -> String {
	let Chars:Vec<char> = Line.chars().collect();

	let mut Out = String::new();

	let mut Quote:Option<char> = None;

	let mut Index = 0usize;

	while Index < Chars.len() {
		let Current = Chars[Index];

		let Next = Chars.get(Index + 1).copied();

		if *In_Block {
			if Current == '*' && Next == Some('/') {
				*In_Block = false;

				Index += 2;

				continue;
			}

			Index += 1;

			continue;
		}

		if let Some(Delimiter) = Quote {
			Out.push(Current);

			if Current == '\\' {
				if let Some(Escaped) = Next {
					Out.push(Escaped);

					Index += 2;

					continue;
				}
			} else if Current == Delimiter {
				Quote = None;
			}

			Index += 1;

			continue;
		}

		if Current == '/' && Next == Some('/') {
			break;
		}

		if Current == '/' && Next == Some('*') {
			*In_Block = true;

			Index += 2;

			continue;
		}

		if Current == '"' || Current == '`' || Current == '\'' {
			Quote = Some(Current);

			Out.push(Current);

			Index += 1;

			continue;
		}

		Out.push(Current);

		Index += 1;
	}

	Out
}

/// Whether a file name is a test module or test file (excluded by policy).
fn Ignored_File(Name:&str) -> bool {
	matches!(
		Name.rsplit_once('.').map(|(Before, _)| Before).unwrap_or(Name),
		"Test" | "Tests" | "tests"
	) || Name.contains(".test.")
		|| Name.contains(".spec.")
}

use bbtree::unsync::BBTreeSet;

use crate::Validate::{
	Options,
	Report,
	Repository::{Relative_To, Walk, Walk_Options},
};
