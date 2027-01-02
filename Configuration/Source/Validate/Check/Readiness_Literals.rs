//! # Validate::Check::Readiness_Literals: readiness timeout/retry literals are ratcheted
//!
//! ## Contract
//!
//! - Readiness and retry paths MUST resolve timeout and retry values from the
//!   single authored policy (`Hosted::Backoff::Policy::Operation_Classes`,
//!   projected to consumers by `Maintain.DecisionPolicy` as `OperationClasses`
//!   / `ResolveOperationClass`), attempt ceilings from
//!   `Hosted::Backoff::Policy::Class_Ceilings.Max_Attempts` through
//!   `Policy::Resolve`, and MUST schedule waits through the shared
//!   clock/readiness owners (`Clock.ts`, `CoordinateReadiness.ts`), never a
//!   local numeric literal or a raw `setInterval(`/`setTimeout(`.
//! - Scanned roots: Common `CoordinateReadiness`, Sky boot waiters and the
//!   bridge readiness/retry/poll installers, Cocoon missing-document,
//!   editor-id, document-relay, storage-flush, notification, exit-gate and
//!   telemetry retry paths, the Relay flow-controller retry bounds and
//!   transport timeout defaults, Mountain DebugREPL forms, the best-effort
//!   proactor configuration and the search cancellation lane.
//! - Two lexical families are reported per file: raw timer calls
//!   (`setInterval(`, `setTimeout(`) in TypeScript, and numeric timeout/retry
//!   literals (a timing/retry identifier assigned or defaulted to a non-zero
//!   number, or a literal `Duration::from_millis`/`from_secs` argument).
//! - `Legacy_Files` is a **removal-only** baseline: each row pins the exact
//!   trimmed source line of every legacy hit and its justification. A hit that
//!   matches an unconsumed baseline line is legacy; every other hit is an
//!   `Error` naming path, line and token. A baseline line that no longer
//!   matches any hit is reported as `Info` so the row shrinks; a row with no
//!   remaining lines must be deleted. Never add a row to hide a new site.
//! - `MUST` report every new hit, not stop at the first.
//! - Registered in `Validate/Check.rs` and `Registry::Validators::Fn` and
//!   covered by the validator count pin in `Test/Derivation/Registration.rs`.
//!
//! ## Limits
//!
//! - Line-oriented scan (`Hosted::Boundary::Scan` for timers, lexical helpers
//!   for literals), not an AST: a token inside a string literal on a code line
//!   is reported, `//` inside a string literal truncates that line, and block
//!   comments are not stripped.
//! - A numeric timer argument on its own line (a multi-line `ScheduleTimeout`
//!   fallback) is not a timing identifier assignment and is not reported here.
//! - Only the named readiness/retry roots are scanned; UI debounce timers and
//!   non-readiness scheduling outside them are out of scope.

/// One legacy readiness file with its removal-only baseline lines.
struct Legacy_File {
	/// Repository-relative forward-slash path.
	Path: &'static str,

	/// Trimmed code lines (before `//`) carrying a raw timer call.
	Timers: &'static [&'static str],

	/// Trimmed code lines (before `//`) carrying a numeric timeout/retry
	/// literal.
	Literals: &'static [&'static str],

	/// Why the remaining lines are still allowed and what replaces them.
	Reason: &'static str,
}

/// Existing readiness-path hits allowed until their owning migration lands.
/// Removal-only: delete a line when it is migrated, delete the row at zero.
const Legacy_Files: &[Legacy_File] = &[
	Legacy_File {
		Path: "Element/Common/TypeScript/Function/CoordinateReadiness.ts",

		Timers: &[],

		Literals: &["const TimeoutMs = Options.TimeoutMs ?? 30000;"],

		Reason: "Shared readiness primitive default budget when a caller omits TimeoutMs; every readiness caller passes the authored Boot/Service timeout; candidate for an explicit policy-derived default",
	},
	Legacy_File {
		Path: "Element/Sky/Source/Workbench/Boot/Function/WaitForHostInvoke.ts",

		Timers: &[],

		Literals: &["IntervalMs = 25,"],

		Reason: "Boot host-invoke poll tick; the timeout now comes from Boot.ServiceReadiness; the tick has no authored row and should be replaced by an event-driven host-ready signal",
	},
	Legacy_File {
		Path: "Element/Sky/Source/Workbench/Boot/Function/WaitForTauriInvoke.ts",

		Timers: &[],

		Literals: &["IntervalMs = 25,"],

		Reason: "Boot Tauri-invoke poll tick; the timeout now comes from Boot.ServiceReadiness; the tick has no authored row and should be replaced by an event-driven Tauri-ready signal",
	},
	Legacy_File {
		Path: "Element/Sky/Source/Function/Sky/Bridge/ServiceReadiness.ts",

		Timers: &[],

		Literals: &[
			"TimeoutMs: Options.TimeoutMs ?? 30000,",
			"const RetryMs = Options.RetryMs ?? 250;",
			"const MaxRetries = Options.MaxRetries ?? 40;",
		],

		Reason: "Shared readiness gate/wait/queue defaults (30 s wait, 250 ms keyed retry, 40 retries); callers opt into explicit bounded retry and the default gate is event-only; candidate policy rows owned by the Sky readiness installer",
	},
	Legacy_File {
		Path: "Element/Sky/Source/Function/Sky/Bridge/InstallProgressTerminalWorkSpace/Function/Bridge/InvokeMountainWithRetry.ts",

		Timers: &[],

		Literals: &["Attempts = 3,"],

		Reason: "Legacy InvokeMountainWithRetry attempt ceiling; the retry waits, delayed output/instance flush timers and the page-lifetime provider poll now schedule through Common Clock and the 500 ms coalescer was deleted in task-205; collapse the retry tables to an activation policy in the terminal installer follow-up",
	},
	Legacy_File {
		Path: "Element/Sky/Source/Function/Sky/Bridge/InstallTaskService.ts",

		Timers: &[],

		Literals: &["MaxRetries: 20,"],

		Reason: "Task-service bootstrap attempt ceiling of 20 exceeds every authored Hosted::Backoff::Policy::Class_Ceilings.Max_Attempts row (Interactive 2, Activation 3, Background 4, Stream 1); the retry interval now comes from Bridge.ServiceReadiness.Retry; the ceiling needs a product/owner decision",
	},
	Legacy_File {
		Path: "Element/Sky/Source/Function/Sky/Bridge/Function/InstallSkyBridge/Value/MaxWiringRetries.ts",

		Timers: &[],

		Literals: &["const MAX_WIRING_RETRIES = 40;"],

		Reason: "Wiring retry attempt ceiling (the delay now comes from Bridge.WiringRetry); the zero-delay diagnostics probe deferral now schedules through Common Clock",
	},
	Legacy_File {
		Path: "Element/Cocoon/Source/Protocol/Server/Function/ExtHost/DocumentRelayReadiness.ts",

		Timers: &[],

		Literals: &["BudgetMilliseconds: number = 1000,"],

		Reason: "LSP relay document-readiness default budget (parameter default) owned by the relay/session lane; candidate for an authored operation-class row",
	},
	Legacy_File {
		Path: "Element/Cocoon/Source/Protocol/Relay/Function/Flow/Limits.ts",

		Timers: &[],

		Literals: &["MaxAttempts: 3,"],

		Reason: "Relay flow-controller attempt ceiling of 3 matches the authored Hosted::Backoff::Policy Activation class ceiling; the retry base and delay ceiling now come from Relay.RetryBase/Relay.RetryCap; the TypeScript consumer awaits the generated DecisionPolicy projection of Class_Ceilings.Max_Attempts",
	},
	Legacy_File {
		Path: "Element/Cocoon/Source/Telemetry/OTLPBridge/Function/CaptureSpan.ts",

		Timers: &[],

		Literals: &["const MAX_ATTEMPTS = 4;", "timeout: 200,"],

		Reason: "Telemetry exporter attempt ceiling and HTTP request timeout; the retry base/cap now come from Telemetry.RetryBase/Telemetry.RetryCap and the retry timer schedules through Common Clock with Timer.Unreference() so it never keeps the ext host alive; request timeout is a candidate policy row",
	},
];

/// Readiness and retry roots scanned for raw timers and policy literals.
const Readiness_Roots: &[&str] = &[
	"Element/Common/TypeScript/Function/CoordinateReadiness.ts",
	"Element/Sky/Source/Workbench/Boot/Function",
	"Element/Sky/Source/Function/Sky/Bridge/ServiceReadiness.ts",
	"Element/Sky/Source/Function/Sky/Bridge/InstallDeadChannelListeners.ts",
	"Element/Sky/Source/Function/Sky/Bridge/InstallProgressTerminalWorkSpace",
	"Element/Sky/Source/Function/Sky/Bridge/InstallTaskService.ts",
	"Element/Sky/Source/Function/Sky/Bridge/Function/InstallSkyBridge",
	"Element/Sky/Source/Function/Sky/Bridge/InstallUIRequests.ts",
	"Element/Sky/Source/Function/Sky/Bridge/InstallTests",
	"Element/Cocoon/Source/Protocol/Reverse/Language/Feature/Function/RetryMissingDocument.ts",
	"Element/Cocoon/Source/Protocol/EditorFlow/Editor/Function/ResolveEditorIDForURI.ts",
	"Element/Cocoon/Source/Protocol/Server/Function/ExtHost/DocumentRelayReadiness.ts",
	"Element/Cocoon/Source/Protocol/Relay/Function/Flow/Limits.ts",
	"Element/Cocoon/Source/Protocol/Relay/Function/Transport/CreateRelay.ts",
	"Element/Cocoon/Source/Protocol/ReverseDefaults/Function/WaitForExtensionHostStorageFlush.ts",
	"Element/Cocoon/Source/Protocol/Server/Function/Notification/RelayNotificationToMountain.ts",
	"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Main.ts",
	"Element/Cocoon/Source/Telemetry/OTLPBridge/Function/CaptureSpan.ts",
	"Element/Mountain/Configuration/Source/Binary/Host/DebugREPL/Forms",
	"Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/ReactorBestEffort/Config.rs",
	"Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Helpers/SearchLane.rs",
];

/// Raw timer tokens banned in TypeScript readiness paths.
const TS_Timer_Tokens: &[&str] = &["setInterval(", "setTimeout("];

/// File suffixes scanned under directory roots.
const Extensions: &[&str] = &[".ts", ".tsx", ".astro", ".rs"];

/// Directory names never descended into while scanning readiness roots.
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

/// Report new raw timers and numeric timeout/retry literals in readiness paths
/// and ratchet the removal-only legacy baseline.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("readiness-literals");

	let mut New_Hits: Vec<String> = Vec::new();

	let mut Shrunk: Vec<String> = Vec::new();

	let mut Scanned: usize = 0;

	let mut Legacy_Remaining: usize = 0;

	let Walk_Options = Walk_Options {
		Extensions: Some(Extensions),

		Ignore_Directories,

		Ignore_File: None,

		Max_Bytes: None,
	};

	let mut Candidates: Vec<(String, std::path::PathBuf)> = Vec::new();

	for Base in Readiness_Roots {
		let Start = Root.join(Base);

		let Files = if Start.is_file() {
			vec![Start]
		} else {
			Walk(&Start, &Walk_Options)
		};

		for File in Files {
			let Relative = Relative_To(&Root, &File);

			if ::Boundary::Test_Path::Fn(&Relative) {
				continue;
			}

			Candidates.push((Relative, File));
		}
	}

	// Each readiness file is independent; scan concurrently on the shared
	// Maintain pool and fold in walk order below so baseline consumption, new
	// hits and shrink notes keep the exact sequential order.
	let Scans: Vec<Option<(usize, Vec<String>, Vec<String>)>> =
		::Runtime::Pool::Ordered::Fn::Fn(&Candidates, |(Relative, File)| {
			let Scan = match Hosted::Scan::File::Text(File) {
				Ok(Text) => {
					let Is_TypeScript = Relative.ends_with(".ts")
						|| Relative.ends_with(".tsx")
						|| Relative.ends_with(".astro");

					let Baseline = Legacy_Files
						.iter()
						.find(|Each| Each.Path == Relative.as_str());

					Some(Scan_Readiness(
						Relative,
						&Text,
						Is_TypeScript,
						Baseline,
					))
				},

				Err(_) => None,
			};

			Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(Scan)
		})
		.unwrap_or_else(|_| {
			Candidates
				.iter()
				.map(|(Relative, File)| {
					match Hosted::Scan::File::Text(File) {
						Ok(Text) => {
							let Is_TypeScript = Relative.ends_with(".ts")
								|| Relative.ends_with(".tsx")
								|| Relative.ends_with(".astro");

							let Baseline = Legacy_Files
								.iter()
								.find(|Each| Each.Path == Relative.as_str());

							Some(Scan_Readiness(
								Relative,
								&Text,
								Is_TypeScript,
								Baseline,
							))
						},

						Err(_) => None,
					}
				})
				.collect()
		});

	for Scan in Scans {
		let Some((Remaining, Hits, Notes)) = Scan else {
			continue;
		};

		Scanned += 1;

		Legacy_Remaining += Remaining;

		New_Hits.extend(Hits);

		Shrunk.extend(Notes);
	}

	if New_Hits.is_empty() {
		Out.Pass(
			"no-new-readiness-literals",

			&format!(
				"{Scanned} readiness/retry file(s) scanned; 0 new raw timers or numeric timeout/retry literals ({Legacy_Remaining} legacy baseline line(s) remain)"
			),
		);
	} else {
		for Hit in &New_Hits {
			Out.Error("no-new-readiness-literals", Hit);
		}
	}

	for Row in Legacy_Files {
		if !Readiness_Roots.iter().any(|Base| {
			Row.Path == *Base
				|| Row.Path.strip_prefix(format!("{Base}/").as_str()).is_some()
		}) {
			Shrunk.push(format!(
				"{}: baseline row is outside the scanned readiness roots; delete it",
				Row.Path
			));
		}
	}

	for Left in &Shrunk {
		Out.Info("shrink-readiness-baseline", Left);
	}

	if Legacy_Remaining > 0 {
		Out.Info(
			"legacy-readiness-literals",

			&format!(
				"{Legacy_Remaining} legacy readiness timer/literal baseline line(s) remain in {} file(s); migrate them to the authored policy and delete the baseline lines",

				Legacy_Files.len()
			),
		);
	}

	Out
}

/// Scan one readiness file against its optional legacy baseline row.
fn Scan_Readiness(
	Relative: &str,

	Text: &str,

	Is_TypeScript: bool,

	Baseline: Option<&Legacy_File>,
) -> (usize, Vec<String>, Vec<String>) {
	let mut Remaining_Timers: Vec<&str> =
		Baseline.map(|Row| Row.Timers.to_vec()).unwrap_or_default();

	let mut Remaining_Literals: Vec<&str> =
		Baseline.map(|Row| Row.Literals.to_vec()).unwrap_or_default();

	let mut Legacy_Remaining = 0usize;

	let mut New_Hits: Vec<String> = Vec::new();

	let mut Shrunk: Vec<String> = Vec::new();

	if Is_TypeScript {
		for Hit in Hosted::Boundary::Scan::Fn(Text, TS_Timer_Tokens) {
			let Code = Trimmed_Code(&Hit.Text);

			if let Some(Index) =
				Remaining_Timers.iter().position(|Each| *Each == Code)
			{
				Remaining_Timers.remove(Index);

				Legacy_Remaining += 1;

				continue;
			}

			New_Hits.push(format!(
				"{Relative}:{}: raw timer `{}` in a readiness path; schedule through the shared Clock owner (or the policy-backed readiness helper)",

				Hit.Line, Hit.Token
			));
		}
	}

	for (Index, Raw_Line) in Text.lines().enumerate() {
		let Code = Trimmed_Code(Raw_Line);

		let Some(Token) = Policy_Literal(Code, Is_TypeScript) else {
			continue;
		};

		if let Some(Position) =
			Remaining_Literals.iter().position(|Each| *Each == Code)
		{
			Remaining_Literals.remove(Position);

			Legacy_Remaining += 1;

			continue;
		}

		New_Hits.push(format!(
			"{Relative}:{}: {Token} `{Code}` in a readiness path; read the authored Operation_Classes row or Class_Ceilings.Max_Attempts through Hosted::Backoff::Policy / ResolveOperationClass",

			Index + 1
		));
	}

	if Baseline.is_some()
		&& Remaining_Timers.is_empty()
		&& Remaining_Literals.is_empty()
	{
		// Entire row consumed: nothing to report.
	} else if Baseline.is_some() {
		for Left in Remaining_Timers {
			Shrunk.push(format!(
				"{Relative}: legacy timer baseline line migrated; delete `{Left}`"
			));
		}

		for Left in Remaining_Literals {
			Shrunk.push(format!(
				"{Relative}: legacy literal baseline line migrated; delete `{Left}`"
			));
		}
	}

	(Legacy_Remaining, New_Hits, Shrunk)
}

/// Trimmed code portion of one source line (text before `//`).
fn Trimmed_Code(Raw_Line: &str) -> &str {
	Raw_Line.split("//").next().unwrap_or(Raw_Line).trim()
}

/// Whether `Identifier` names a timeout/retry/poll budget or attempt ceiling.
fn Timing_Identifier(Identifier: &str) -> bool {
	let Lower = Identifier.to_ascii_lowercase();

	[
		"timeout", "retry", "retries", "backoff", "poll", "interval", "delay",
		"budget", "deadline", "attempt", "attempts", "wait", "sleep", "timer",
	]
	.iter()
	.any(|Key| Lower.contains(*Key))
}

/// Trailing identifier characters of `Prefix`.
fn Trailing_Identifier(Prefix: &str) -> String {
	Prefix
		.trim_end()
		.chars()
		.rev()
		.take_while(|Ch| Ch.is_ascii_alphanumeric() || *Ch == '_')
		.collect::<String>()
		.chars()
		.rev()
		.collect()
}

/// Whether a numeric token is a non-zero budget rather than an event-only `0`.
fn Nonzero_Number(Rest: &str) -> bool {
	let Token: String = Rest
		.chars()
		.take_while(|Ch| Ch.is_ascii_alphanumeric() || *Ch == '_')
		.collect();

	if Token.is_empty() {
		return false;
	}

	!Token.chars().all(|Ch| Ch == '0' || Ch == '_' || Ch == 'x' || Ch == 'X')
}

/// A timing/retry identifier assigned or defaulted to a non-zero number.
fn Assignment_Literal(Line: &str) -> Option<&'static str> {
	// Loop counters (`for (let Attempt = 1; ...)`) are iteration indices, not
	// timeout/retry budgets.
	if Line.starts_with("for (") {
		return None;
	}

	let Bytes = Line.as_bytes();

	for (Index, Byte) in Bytes.iter().enumerate() {
		if *Byte != b'=' && *Byte != b':' {
			continue;
		}

		let Previous = if Index == 0 { b' ' } else { Bytes[Index - 1] };

		let Next =
			if Index + 1 >= Bytes.len() { b' ' } else { Bytes[Index + 1] };

		if *Byte == b':' && (Previous == b':' || Next == b':') {
			continue;
		}

		if *Byte == b'=' {
			if matches!(
				Previous,
				b'=' | b'!'
					| b'<'
					| b'>'
					| b'+'
					| b'-'
					| b'*'
					| b'/'
					| b'%'
					| b'&'
					| b'|'
					| b'^'
			) {
				continue;
			}

			if Next == b'>' {
				continue;
			}
		}

		let Identifier = Trailing_Identifier(&Line[..Index]);

		if !Identifier.is_empty() && Timing_Identifier(&Identifier) {
			// A Rust const may carry a type annotation before the value
			// (`pub const NAME:u64 = 15_000;`); read the value after `=` when
			// one follows the first delimiter.
			let After = &Line[Index + 1..];

			let Value = match *Byte == b':' {
				true => {
					match After.find('=') {
						Some(Eq) => &After[Eq + 1..],

						None => After,
					}
				},

				false => After,
			};

			let Rest = Value.trim_start();

			if Rest.chars().next().is_some_and(|Ch| Ch.is_ascii_digit())
				&& Nonzero_Number(Rest)
			{
				return Some("numeric timeout/retry literal");
			}
		}

		break;
	}

	if let Some(Position) = Line.find("??") {
		let Identifier = Trailing_Identifier(&Line[..Position]);

		let Rest = Line[Position + 2..].trim_start();

		if Timing_Identifier(&Identifier)
			&& Rest.chars().next().is_some_and(|Ch| Ch.is_ascii_digit())
			&& Nonzero_Number(Rest)
		{
			return Some("numeric timeout/retry default literal");
		}
	}

	None
}

/// A literal millisecond/second duration argument in Rust.
fn Duration_Literal(Line: &str) -> Option<&'static str> {
	for Token in ["Duration::from_millis(", "Duration::from_secs("] {
		if let Some(Position) = Line.find(Token) {
			let Rest = Line[Position + Token.len()..].trim_start();

			if Rest.chars().next().is_some_and(|Ch| Ch.is_ascii_digit())
				&& Nonzero_Number(Rest)
			{
				return Some("numeric duration literal");
			}
		}
	}

	None
}

/// Whether one code line carries a numeric timeout/retry literal.
fn Policy_Literal(Line: &str, Is_TypeScript: bool) -> Option<&'static str> {
	if Line.is_empty() {
		return None;
	}

	if !Is_TypeScript {
		if let Some(Hit) = Duration_Literal(Line) {
			return Some(Hit);
		}
	}

	Assignment_Literal(Line)
}

use ::ValidateModel::{
	Options,
	Report,
	Repository::{Relative_To, Walk, Walk_Options},
};
