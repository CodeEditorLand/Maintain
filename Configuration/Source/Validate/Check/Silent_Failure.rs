//! # Validate::Check::Silent_Failure: ratchet silent failure sites in bridge/installer code
//!
//! ## Contract
//!
//! - First-party bridge/installer code MUST NOT silently swallow failures. This
//!   validator makes the policy durable and parser-backed:
//!   - TypeScript/JavaScript (OXC AST through the shared
//!     `Syntactic::TypeScript::Parse::File` boundary): `empty-catch` for a
//!     `catch` body with no statements (comment-only bodies are empty in the
//!     AST), `swallow-only-catch` for a `catch` body whose statements only
//!     swallow (`return;`/`return undefined;`, `continue`, `break`, `void`,
//!     bare expressions, empty blocks), and `promise-catch-swallow` for
//!     `.catch(() => {})` / `.catch(function () {})` handlers with an empty or
//!     swallow-only block.
//!   - Rust (syn parse validation plus `proc_macro2` token trees, the lexer syn
//!     itself uses): `let-underscore-call` for `let _ = <call-like>;` and
//!     `best-effort-silent` for a `Best_Effort(...)` handler with no
//!     diagnostic/logging sink. Macro bodies (`M!(value |> Best_Effort(...))`,
//!     `effect!(run_time, { ... })`) are token trees rather than Rust
//!     expressions, so token-tree traversal is required to see them.
//! - Justified idempotent disposal is allowed and not counted:
//!   - a comment marker inside the catch/`.catch` span (or immediately before
//!     the `catch` keyword) containing `swallow-policy: justified`,
//!     `idempotent`, `already closed`/`already disposed`/`already removed`/...,
//!     `cleanup only`, `teardown only`, `safe to ignore`, `intentionally
//!     ignored`, `expected close`/`expected failure`/...;
//!   - an enclosing disposal-named function (`Dispose*`, `Dismiss`, `Close*`,
//!     `Release*`, `Remove*`, ...);
//!   - a `try` block whose statements are all disposal-named calls
//!     (`dispose?.()`, `close()`, `abort()`, ...), or a `.catch` attached to a
//!     disposal call;
//!   - a `let _ =` whose RHS calls a disposal-named function/method, or whose
//!     source line/preceding two lines carry a marker comment, or whose
//!     contiguous comment block immediately above carries the marker phrase
//!     (the block is joined so a wrapped marker still matches).
//! - Scope is the first-party bridge/installer trees: `Element/Sky/Source`,
//!   `Element/Cocoon/Source`, `Element/Wind/Source`,
//!   `Element/Common/TypeScript` for TS/JS; `Substrate/Hosted/Source`,
//!   `Substrate/Factory/Source`, and Mountain `IPC`, `RPC`, `Track`, `RunTime`,
//!   `Environment/Transport`, `Environment/Interface` for Rust. Tests,
//!   fixtures, generated output, vendored code and documentation are excluded.
//! - Ratchet: the baseline at
//!   `Element/Maintain/Configuration/Validate/Baseline/silent-failure.json`
//!   (schema 2) is a removal-only allowlist of individual sites. Every site
//!   entry carries `Rule`, `Path`, `Line`, a content `Fingerprint` (`rule +
//!   path + normalized source line`), an explicit `Justification` and an
//!   explicit `Expires` calendar date (UTC). Every rule in `Rule::All` also has
//!   `Justification`, `Expires` and the informational site `Count`.
//!   - A current finding whose `(Rule, Path, Fingerprint)` has no allowance, or
//!     whose bucket count exceeds the allowance, is an `Error` - even when the
//!     aggregate rule count is unchanged, so new or changed files cannot
//!     relocate silent debt into the baseline.
//!   - A bucket with fewer current findings than baseline entries is `Info`
//!     debt reduction; an unchanged bucket rolls up into one `Pass` per rule.
//!   - A missing baseline, missing rule metadata, empty justification, invalid
//!     or expired `Expires`, malformed site entry or rule/site count mismatch
//!     is an `Error`.
//!   - Only `--UpdateBaseline` writes. It is removal-only: it shrinks buckets
//!     to the current findings, refreshes `Line` locations, preserves existing
//!     per-site justifications and expiries, and refuses (without writing) to
//!     add any site fingerprint that the existing baseline does not allow. It
//!     only seeds new site entries when no baseline exists yet.
//! - `MUST` be registered in `Validate::Registry::All`, which makes it run in
//!   `Maintain Validate` and in `Maintain Gate` through
//!   `Gate::Derivation::ValidationHarnessCheck`.
//! - `MUST NOT` use regex or raw text scanning to recover AST data; the only
//!   raw text reads are comment marker checks, source line snippets and token
//!   tree tokenization through `proc_macro2`.
//!
//! ## Limits
//!
//! - `let-underscore-call` is intentionally conservative: without type
//!   information any call-like RHS (call, method call, macro, `.await`, `?`, or
//!   a block containing one) counts as result-bearing. Pure `let _ =
//!   value;`/field reads are neutral and not counted.
//! - The TS catch rule flags empty and no-op-only bodies; recovery/fallback
//!   bodies that perform work or return a value are outside this ratchet and
//!   are reviewed separately.
//! - Fingerprints are content-based (`rule`, repository path and the
//!   whitespace-normalized source line) and bucket counts are multisets, so
//!   adding an identical site in the same file still exceeds its bucket. A
//!   baseline entry records its last known `Line` for reviewers; line shifts
//!   within the same file do not invalidate an otherwise unchanged site.
//! - A file that cannot be parsed is a `Warning` and is skipped, never silently
//!   treated as clean.

/// Relative path of the silent-failure ratchet baseline.
pub const Baseline_Relative:&str =
	"Element/Maintain/Configuration/Validate/Baseline/silent-failure.json";

/// Baseline schema version written and accepted by this validator.
pub const Baseline_Schema:u64 = 2;

/// Expiry stamped on site entries when a baseline is seeded for the first time.
/// Existing per-site expiries are preserved by `--UpdateBaseline`; renewing an
/// expired allowance requires an explicit edit with a fresh justification.
pub const Default_Expiry:&str = "2027-06-30";

/// First-party TypeScript/JavaScript bridge and installer roots.
const TS_Roots:&[&str] = &[
	"Element/Sky/Source",

	"Element/Cocoon/Source",

	"Element/Wind/Source",

	"Element/Common/TypeScript",
];

/// First-party Rust bridge and installer roots.
const Rust_Roots:&[&str] = &[
	"Substrate/Hosted/Source",

	"Substrate/Factory/Source",

	"Element/Mountain/Configuration/Source/IPC",

	"Element/Mountain/Configuration/Source/RPC",

	"Element/Mountain/Configuration/Source/Track",

	"Element/Mountain/Configuration/Source/RunTime",

	"Element/Mountain/Configuration/Source/Environment/Transport",

	"Element/Mountain/Configuration/Source/Environment/Interface",
];

/// TypeScript/JavaScript source suffixes.
const TS_Extensions:&[&str] =
	&[".ts", ".tsx", ".mts", ".cts", ".mjs", ".cjs", ".js", ".jsx"];

/// Directory names never scanned.
const Ignore_Directories:&[&str] = &[
	"Target",

	"target",

	"node_modules",

	"Generated",

	"generated",

	"Documentation",

	"Test",

	"tests",

	"TestHarness",

	"fixtures",

	"fixture",

	"testdata",

	"vendor",

	"vendored",

	"third_party",

	"dist",

	"coverage",

	".git",

	".turbo",

	".astro",

	"Dependency",

	"doc",

	"__tests__",
];

/// Comment phrases that explicitly justify idempotent disposal/expected
/// failure.
const Justification_Phrases:&[&str] = &[
	"swallow-policy: justified",

	"swallow-policy:justified",

	"idempotent",

	"already closed",

	"already disposed",

	"already released",

	"already stopped",

	"already removed",

	"already cancelled",

	"already canceled",

	"already gone",

	"already shut",

	"cleanup only",

	"teardown only",

	"safe to ignore",

	"intentionally ignored",

	"intentionally swallowed",

	"expected close",

	"expected dispose",

	"expected abort",

	"expected cancel",

	"expected teardown",

	"expected failure",
];

/// Action verbs whose callee/function names are idempotent disposal.
const Disposal_Verbs:&[&str] = &[
	"dispose",

	"dismiss",

	"close",

	"cleanup",

	"teardown",

	"shutdown",

	"terminate",

	"stop",

	"destroy",

	"abort",

	"kill",

	"cancel",

	"release",

	"detach",

	"unregister",

	"remove",

	"delete",

	"clear",

	"reset",

	"disconnect",

	"finalize",

	"drop",

	"unlink",
];

/// Identifiers that count as an observable diagnostic/logging sink inside a
/// `Best_Effort` handler.
const Sink_Idents:&[&str] = &[
	"dev_log",

	"eprintln",

	"println",

	"tracing",

	"log",

	"RecordDiagnostic",

	"ReportFailure",

	"report_failure",

	"reportFailure",

	"Diagnostic",

	"warn",

	"error",

	"info",

	"debug",

	"trace",
];

/// One ratcheted silent-failure rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rule {

	/// TypeScript `catch` with an empty body.
	Empty_Catch,

	/// TypeScript `catch` whose statements only swallow.
	Swallow_Only_Catch,

	/// `.catch(() => {})` / `.catch(function () {})` with an empty/swallow
	/// body.
	Promise_Catch_Swallow,

	/// Rust `let _ = <call-like>;` discard.
	Let_Underscore_Call,

	/// Rust `Best_Effort(...)` handler without a diagnostic sink.
	Best_Effort_Silent,
}

impl Rule {

	/// Every rule in stable report/baseline order.
	pub const All:[Rule; 5] = [
		Rule::Empty_Catch,

		Rule::Swallow_Only_Catch,

		Rule::Promise_Catch_Swallow,

		Rule::Let_Underscore_Call,

		Rule::Best_Effort_Silent,
	];

	/// Kebab-case rule name used in the baseline and report rows.
	pub fn Name(self) -> &'static str {
		match self {
			Rule::Empty_Catch => "empty-catch",

			Rule::Swallow_Only_Catch => "swallow-only-catch",

			Rule::Promise_Catch_Swallow => "promise-catch-swallow",

			Rule::Let_Underscore_Call => "let-underscore-call",

			Rule::Best_Effort_Silent => "best-effort-silent",
		}
	}

	/// Resolve a baseline rule name back to its rule.
	pub fn From_Name(Name:&str) -> Option<Rule> {
		Rule::All.into_iter().find(|Each| Each.Name() == Name)
	}

	/// One-line remediation guidance for a regression row.
	pub fn Hint(self) -> &'static str {
		match self {
			Rule::Empty_Catch | Rule::Swallow_Only_Catch => {
				"record through RecordDiagnostic/Hosted::Diagnostic, rethrow, or add a `swallow-policy: justified idempotent` marker for real disposal"
			},

			Rule::Promise_Catch_Swallow => {
				"handle the rejection (record it or return a recovery value) or mark idempotent disposal"
			},

			Rule::Let_Underscore_Call => {
				"propagate with `?`, handle explicitly, or use `Best_Effort(..., |Error| diagnostic)`; disposal callees and marker comments are allowed"
			},

			Rule::Best_Effort_Silent => {
				"pass a handler that records the failure (dev_log/tracing/Hosted::Diagnostic)"
			},
		}
	}

	/// Explicit justification stored with the baseline count. The baseline is
	/// never allowed to carry an unexplained allowance.
	pub fn Justification(self) -> &'static str {
		match self {
			Rule::Empty_Catch => {
				"Legacy first-party bridge/installer catches with an empty body (comment-only bodies are empty in the AST). New debt must record through RecordDiagnostic/Hosted::Diagnostic, rethrow, or carry a swallow-policy justified disposal marker."
			},

			Rule::Swallow_Only_Catch => {
				"Legacy catches whose body only swallows (return/continue/break/void/no-op statements). New debt must observe the failure or be marked as justified idempotent disposal."
			},

			Rule::Promise_Catch_Swallow => {
				"Legacy `.catch(() => {})` promise handlers with an empty or swallow-only block. New handlers must record the failure or carry a justified disposal marker."
			},

			Rule::Let_Underscore_Call => {
				"Legacy `let _ = <call-like>;` discards in Mountain/Hosted/Factory bridge code. Replace with propagation or Best_Effort(..., |Error| diagnostic); idempotent disposal callees and justified marker comments are excluded."
			},

			Rule::Best_Effort_Silent => {
				"Legacy Best_Effort handlers with no diagnostic/logging sink. New Best_Effort calls must pass a handler that records the failure through Hosted::Diagnostic or dev_log/tracing."
			},
		}
	}
}

/// One silent-failure finding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {

	/// Which rule matched.
	pub Rule:Rule,

	/// Repository-relative path.
	pub Path:String,

	/// 1-based line number.
	pub Line:usize,

	/// Bounded description.
	pub Detail:String,

	/// Content fingerprint of the site (`rule + path + normalized source
	/// line`).
	pub Fingerprint:String,
}

/// Aggregated scan result for one repository root.
#[derive(Debug, Default)]
pub struct Scan_Result {

	/// Findings in walk/visit order.
	pub Findings:Vec<Finding>,

	/// Number of TS/JS files parsed.
	pub TypeScript_Files:usize,

	/// Number of Rust files tokenized.
	pub Rust_Files:usize,

	/// Parse/read warnings; skipped files are never silently clean.
	pub Warnings:Vec<String>,
}

/// One source comment span with its raw text (delimiters included).
#[derive(Debug, Clone)]
struct Comment_Info {

	Start:usize,

	End:usize,

	Value:String,
}

/// Classified TypeScript catch body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Catch_Class {

	/// No statements (comments do not appear in the AST body).
	Empty,

	/// Only no-op swallow statements.
	Swallow_Only,

	/// Observable, propagating, recovering or otherwise meaningful work.
	Other,
}

/// Whether comment text carries an explicit justification marker.
pub fn Is_Justified_Marker(Text:&str) -> bool {

	let Lower = Text.to_lowercase();

	Justification_Phrases.iter().any(|Phrase| Lower.contains(*Phrase))
}

/// 64-bit FNV-1a over the fingerprint material.
fn Fnv1a64(Text:&str) -> u64 {

	let mut Hash:u64 = 0xCBF29CE484222325;

	for Byte in Text.as_bytes() {
		Hash ^= u64::from(*Byte);

		Hash = Hash.wrapping_mul(0x100000001B3);
	}

	Hash
}

/// Stable content fingerprint for one silent site.
pub fn Site_Fingerprint(Rule:Rule, Path:&str, Source_Line:&str) -> String {

	let Normalized =
		Source_Line.split_whitespace().collect::<Vec<&str>>().join(" ");

	let Material = format!("{}\n{}\n{}", Rule.Name(), Path, Normalized);

	format!("{:016x}", Fnv1a64(&Material))
}

/// Whether `Text` is a `YYYY-MM-DD` calendar date.
pub fn Is_ISO_Date(Text:&str) -> bool {

	if Text.len() != 10 {
		return false;
	}

	let Bytes = Text.as_bytes();

	if Bytes[4] != b'-' || Bytes[7] != b'-' {
		return false;
	}

	for (Index, Byte) in Bytes.iter().enumerate() {
		if Index == 4 || Index == 7 {
			continue;
		}

		if !Byte.is_ascii_digit() {
			return false;
		}
	}

	let Month = Text[5..7].parse::<u32>().unwrap_or(0);

	let Day = Text[8..10].parse::<u32>().unwrap_or(0);

	(1..=12).contains(&Month) && (1..=31).contains(&Day)
}

/// Whether a valid `YYYY-MM-DD` expiry has passed relative to `Today`.
pub fn Is_Expired(Expires:&str, Today:&str) -> bool { Expires < Today }

/// Convert days since the Unix epoch to a proleptic Gregorian calendar date.
fn Civil_From_Days(Days:i64) -> (i64, i64, i64) {

	let Shifted = Days + 719_468;

	let Era = if Shifted >= 0 { Shifted } else { Shifted - 146_096 } / 146_097;

	let Day_Of_Era = Shifted - Era * 146_097;

	let Year_Of_Era = (Day_Of_Era - Day_Of_Era / 1460 + Day_Of_Era / 36_524
		- Day_Of_Era / 146_096)

		/ 365;

	let Year = Year_Of_Era + Era * 400;

	let Day_Of_Year =
		Day_Of_Era - (365 * Year_Of_Era + Year_Of_Era / 4 - Year_Of_Era / 100);

	let Month_Part = (5 * Day_Of_Year + 2) / 153;

	let Day = Day_Of_Year - (153 * Month_Part + 2) / 5 + 1;

	let Month = if Month_Part < 10 { Month_Part + 3 } else { Month_Part - 9 };

	(if Month <= 2 { Year + 1 } else { Year }, Month, Day)
}

/// Current UTC calendar date as `YYYY-MM-DD`.
pub fn Today_UTC() -> String {

	let Millis = Hosted::Time::Now_Millis::Fn() as i64;

	let (Year, Month, Day) = Civil_From_Days(Millis.div_euclid(86_400_000));

	format!("{Year:04}-{Month:02}-{Day:02}")
}

/// Whether a callee/function name is an idempotent disposal action.
pub fn Is_Disposal_Name(Name:&str) -> bool {

	let Lower = Name.to_lowercase();

	Disposal_Verbs.iter().any(|Verb| Lower.starts_with(*Verb))
}

/// Whether a TS/JS file name is a test or declaration file.
fn Is_Test_TypeScript(Name:&str) -> bool {

	let Lower = Name.to_ascii_lowercase();

	if Lower.ends_with(".d.ts") {
		return true;
	}

	for Suffix in [
		".test.ts",

		".spec.ts",

		".test.tsx",

		".spec.tsx",

		".test.js",

		".spec.js",

		".test.mjs",

		".spec.mjs",

		".test.cjs",

		".spec.cjs",
	] {
		if Lower.ends_with(Suffix) {
			return true;
		}
	}

	if Lower.starts_with("test.")

		|| Lower.starts_with("test_")

		|| Lower.starts_with("test-")

	{
		return true;
	}

	matches!(Lower.as_str(), "test.ts" | "tests.ts" | "test.js" | "tests.js")
}

/// Whether a Rust file name is a test file.
fn Is_Test_Rust(Name:&str) -> bool {

	let Lower = Name.to_ascii_lowercase();

	if !Lower.ends_with(".rs") {
		return false;
	}

	let Stem = &Lower[..Lower.len() - 3];

	Stem == "test"
		|| Stem == "tests"
		|| Stem.ends_with("_test")

		|| Stem.ends_with("_tests")

		|| Stem.ends_with("-test")

		|| Stem.ends_with("-tests")

		|| Stem.ends_with(".test")

		|| Stem.ends_with(".tests")
}

/// Scan every in-scope TS/JS and Rust file under `Root`.
pub fn Scan(Root:&Path) -> Scan_Result {

	let mut Result = Scan_Result::default();

	let Ignore_TypeScript = |Name:&str| Is_Test_TypeScript(Name);

	let TypeScript_Options = Walk_Options {
		Extensions:Some(TS_Extensions),

		Ignore_Directories,

		Ignore_File:Some(&Ignore_TypeScript),

		Max_Bytes:None,
	};

	let mut TypeScript_Files:Vec<(String, std::path::PathBuf)> = Vec::new();

	for Root_Relative in TS_Roots {
		let Start = Root.join(Root_Relative);

		if !Is_Directory(&Start) {
			continue;
		}

		for File in Walk(&Start, &TypeScript_Options) {
			TypeScript_Files.push((Relative_To(Root, &File), File));
		}
	}

	// Each file's read, parse and scan is independent; scan concurrently on
	// the shared Maintain pool and fold in walk order below so findings and
	// warnings keep the exact sequential order.
	let TypeScript_Outcomes:Vec<Scanned_File> =
		::Runtime::Pool::Ordered::Fn::Fn(&TypeScript_Files, |(Relative, File)| {
			Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(Scan_TypeScript_File(
				Relative, File,
			))
		})
		.unwrap_or_else(|_| {
			TypeScript_Files
				.iter()
				.map(|(Relative, File)| Scan_TypeScript_File(Relative, File))
				.collect()
		});

	for Outcome in TypeScript_Outcomes {
		match Outcome {
			Scanned_File::Unreadable(Error) => Result.Warnings.push(Error),

			Scanned_File::Scanned { Findings, Warning } => {
				Result.TypeScript_Files += 1;

				Result.Findings.extend(Findings);

				if let Some(Warning) = Warning {
					Result.Warnings.push(Warning);
				}
			},
		}
	}

	let Ignore_Rust = |Name:&str| Is_Test_Rust(Name);

	let Rust_Options = Walk_Options {
		Extensions:Some(&[".rs"]),

		Ignore_Directories,

		Ignore_File:Some(&Ignore_Rust),

		Max_Bytes:None,
	};

	let mut Rust_Files:Vec<(String, std::path::PathBuf)> = Vec::new();

	for Root_Relative in Rust_Roots {
		let Start = Root.join(Root_Relative);

		if !Is_Directory(&Start) {
			continue;
		}

		for File in Walk(&Start, &Rust_Options) {
			Rust_Files.push((Relative_To(Root, &File), File));
		}
	}

	let Rust_Outcomes:Vec<Scanned_Rust_File> =
		::Runtime::Pool::Ordered::Fn::Fn(&Rust_Files, |(Relative, File)| {
			Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(Scan_Rust_File(
				Relative, File,
			))
		})
		.unwrap_or_else(|_| {
			Rust_Files
				.iter()
				.map(|(Relative, File)| Scan_Rust_File(Relative, File))
				.collect()
		});

	for Outcome in Rust_Outcomes {
		match Outcome {
			Scanned_Rust_File::Unreadable(Error) => Result.Warnings.push(Error),

			Scanned_Rust_File::Scanned { Findings, Warnings } => {
				Result.Rust_Files += 1;

				Result.Findings.extend(Findings);

				Result.Warnings.extend(Warnings);
			},
		}
	}

	Result
}

/// One TypeScript/JavaScript file's independent scan outcome.
enum Scanned_File {

	Unreadable(String),

	Scanned { Findings:Vec<Finding>, Warning:Option<String> },
}

/// Read, parse and scan one TypeScript/JavaScript file.
fn Scan_TypeScript_File(Relative:&str, File:&Path) -> Scanned_File {

	match Read_Text(File) {
		Err(Error) => Scanned_File::Unreadable(Error),

		Ok(Text) => {
			match Scan_TypeScript(Relative, &Text) {
				Ok(Found) => {
					Scanned_File::Scanned { Findings:Found, Warning:None }
				},

				Err(Error) => Scanned_File::Scanned {
					Findings:Vec::new(),

					Warning:Some(format!("{Relative}: {Error}")),
				},
			}
		},
	}
}

/// One Rust file's independent scan outcome.
enum Scanned_Rust_File {

	Unreadable(String),

	Scanned { Findings:Vec<Finding>, Warnings:Vec<String> },
}

/// Read, parse-validate and scan one Rust file.
fn Scan_Rust_File(Relative:&str, File:&Path) -> Scanned_Rust_File {

	match Read_Text(File) {
		Err(Error) => Scanned_Rust_File::Unreadable(Error),

		Ok(Text) => {
			let mut Warnings:Vec<String> = Vec::new();

			if let Err(Error) = syn::parse_file(&Text) {
				Warnings.push(format!(
					"{Relative}: syn parse validation: {Error}"
				));
			}

			let Findings = match Scan_Rust(Relative, &Text) {
				Ok(Found) => Found,

				Err(Error) => {
					Warnings.push(format!("{Relative}: {Error}"));

					Vec::new()
				},
			};

			Scanned_Rust_File::Scanned { Findings, Warnings }
		},
	}
}

/// One site allowance parsed from the baseline allowlist.
#[derive(Debug, Clone)]
struct Baseline_Site {

	Rule:Rule,

	Path:String,

	Line:usize,

	Fingerprint:String,

	Justification:String,

	Expires:String,
}

/// Parsed baseline allowlist and per-rule metadata.
#[derive(Debug, Default)]
struct Baseline_Data {

	/// Rule name -> `(Justification, Expires, informational Count)`.
	Rules:BBTreeMap<String, (String, String, usize)>,

	Sites:Vec<Baseline_Site>,

	Valid:bool,
}

/// Parse and structurally validate one baseline document, reporting errors.
fn Parse_Baseline(
	Value:&serde_json::Value,

	Relative:&str,

	Out:&mut Report::Report,
) -> Baseline_Data {

	let mut Data = Baseline_Data::default();

	let mut Valid = true;

	match Value.get("Schema").and_then(serde_json::Value::as_u64) {
		Some(Schema) if Schema == Baseline_Schema => {},

		Some(Schema) => {
			Out.Error(
				"parse ratchet baseline",

				&format!(
					"{Relative}: unsupported Schema {Schema}; expected {Baseline_Schema}"
				),
			);

			Valid = false;
		},

		None => {
			Out.Error(
				"parse ratchet baseline",

				&format!(
					"{Relative}: missing integer Schema (expected {Baseline_Schema})"
				),
			);

			Valid = false;
		},
	}

	if let Some(Rules) =
		Value.get("Rules").and_then(serde_json::Value::as_object)

	{
		for (Name, Entry) in Rules {
			let Justification = Entry
				.get("Justification")
				.and_then(serde_json::Value::as_str)
				.unwrap_or("")
				.to_string();

			let Expires = Entry
				.get("Expires")
				.and_then(serde_json::Value::as_str)
				.unwrap_or("")
				.to_string();

			if Rule::From_Name(Name).is_none() {
				Out.Error(
					"parse ratchet baseline",

					&format!("{Relative}: unknown rule {Name}"),
				);

				Valid = false;
			}

			match Entry
				.get("Count")
				.and_then(serde_json::Value::as_u64)
				.map(|Each| Each as usize)

			{
				Some(Count) => {
					Data.Rules
						.insert(Name.clone(), (Justification, Expires, Count));
				},

				None => {
					Out.Error(
						"parse ratchet baseline",

						&format!(
							"{Relative}: rule {Name} has no integer Count"
						),
					);

					Valid = false;
				},
			}
		}
	} else {
		Out.Error(
			"parse ratchet baseline",

			&format!("{Relative} has no `Rules` object"),
		);

		Valid = false;
	}

	if let Some(Sites) =
		Value.get("Sites").and_then(serde_json::Value::as_array)

	{
		for (Index, Entry) in Sites.iter().enumerate() {
			let Rule_Name = Entry
				.get("Rule")
				.and_then(serde_json::Value::as_str)
				.unwrap_or("");

			let Some(Rule) = Rule::From_Name(Rule_Name) else {
				Out.Error(
					"parse ratchet baseline",

					&format!(
						"{Relative}: site {Index} names unknown rule `{Rule_Name}`"
					),
				);

				Valid = false;

				continue;
			};

			let Path = Entry
				.get("Path")
				.and_then(serde_json::Value::as_str)
				.unwrap_or("")
				.to_string();

			let Fingerprint = Entry
				.get("Fingerprint")
				.and_then(serde_json::Value::as_str)
				.unwrap_or("")
				.to_string();

			let Justification = Entry
				.get("Justification")
				.and_then(serde_json::Value::as_str)
				.unwrap_or("")
				.to_string();

			let Expires = Entry
				.get("Expires")
				.and_then(serde_json::Value::as_str)
				.unwrap_or("")
				.to_string();

			let Some(Line) = Entry
				.get("Line")
				.and_then(serde_json::Value::as_u64)
				.map(|Each| Each as usize)

			else {
				Out.Error(
					"parse ratchet baseline",

					&format!("{Relative}: site {Index} has no integer Line"),
				);

				Valid = false;

				continue;
			};

			if Path.trim().is_empty()

				|| Line == 0
				|| Fingerprint.trim().is_empty()

			{
				Out.Error(
					"parse ratchet baseline",

					&format!(
						"{Relative}: site {Index} needs a Path, a positive Line and a Fingerprint"
					),
				);

				Valid = false;

				continue;
			}

			Data.Sites.push(Baseline_Site {
				Rule,

				Path,

				Line,

				Fingerprint,

				Justification,

				Expires,
			});
		}
	} else {
		Out.Error(
			"parse ratchet baseline",

			&format!("{Relative} has no `Sites` array"),
		);

		Valid = false;
	}

	Data.Valid = Valid;

	Data
}

/// Run the silent-failure ratchet; returns a report.
pub fn Run(Options:&Options::ValidateModelOptionsRow) -> Report::Report {

	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("silent-failure");

	let Baseline_Path = Root.join(Baseline_Relative);

	let Scanned = Scan(&Root);

	for Warning in &Scanned.Warnings {
		Out.Warn("parse skipped", Warning);
	}

	let mut Counts:BBTreeMap<Rule, usize> = BBTreeMap::new();

	for Finding in &Scanned.Findings {
		*Counts.entry(Finding.Rule).or_insert(0) += 1;
	}

	let Summary = Rule::All
		.iter()
		.map(|Each| {
			format!(
				"{}={}",

				Each.Name(),

				Counts.get(Each).copied().unwrap_or(0)
			)
		})
		.collect::<Vec<String>>()
		.join(", ");

	Out.Info(
		"silent-failure scan",

		&format!(
			"{} TypeScript/JavaScript + {} Rust file(s) scanned; {} finding(s): {Summary}",

			Scanned.TypeScript_Files, Scanned.Rust_Files, Scanned.Findings.len()
		),
	);

	let Today = Today_UTC();

	let mut Existing:Option<Baseline_Data> = None;

	if Is_File(&Baseline_Path) {
		match Read_JSON(&Baseline_Path) {
			Ok(Value) => {
				Existing =
					Some(Parse_Baseline(&Value, Baseline_Relative, &mut Out));
			},

			Err(Error) => {
				Out.Error("parse ratchet baseline", &Error);

				Existing = Some(Baseline_Data::default());
			},
		}
	}

	let mut Allowed:BBTreeMap<(Rule, String, String), Vec<&Baseline_Site>> =
		BBTreeMap::new();

	if let Some(Data) = &Existing {
		for Site in &Data.Sites {
			Allowed
				.entry((Site.Rule, Site.Path.clone(), Site.Fingerprint.clone()))
				.or_default()
				.push(Site);
		}

		for Entries in Allowed.values_mut() {
			Entries.sort_by_key(|Each| Each.Line);
		}
	}

	let mut Current:BBTreeMap<(Rule, String, String), Vec<&Finding>> =
		BBTreeMap::new();

	for Finding in &Scanned.Findings {
		Current
			.entry((
				Finding.Rule,

				Finding.Path.clone(),

				Finding.Fingerprint.clone(),
			))
			.or_default()
			.push(Finding);
	}

	for Findings in Current.values_mut() {
		Findings.sort_by_key(|Each| Each.Line);
	}

	if Options.Update_Baseline {
		if let Some(Data) = &Existing {
			if !Data.Valid {
				Out.Error(
					"update ratchet baseline",

					"the existing baseline is invalid; fix its metadata before updating",
				);

				return Out;
			}

			let mut Added = false;

			for (Key, Findings) in &Current {
				let Allowed_Count = Allowed.get(Key).map(Vec::len).unwrap_or(0);

				if Findings.len() > Allowed_Count {
					Added = true;

					let Extra:Vec<String> = Findings
						.iter()
						.skip(Allowed_Count)
						.map(|Each| format!("{}:{}", Each.Path, Each.Line))
						.collect();

					Out.Error(
						"refuse to add silent sites",

						&format!(
							"{} unallowed site(s) in {} for rule {} (fingerprint {}); {}; sites: {}",

							Findings.len() - Allowed_Count,

							Key.1,

							Key.0.Name(),

							Key.2,

							Key.0.Hint(),

							Sample(&Extra, 8)
						),
					);
				}
			}

			if Added {
				Out.Error(
					"baseline not updated",

					"removal-only ratchet: --UpdateBaseline never adds site allowances; fix the new sites or add a `swallow-policy: justified` marker for real disposal",
				);

				return Out;
			}
		}

		let mut Rules = serde_json::Map::new();

		for Rule in Rule::All {
			let Existing_Rule =
				Existing.as_ref().and_then(|Data| Data.Rules.get(Rule.Name()));

			let Justification = Existing_Rule
				.map(|(Justification, ..)| Justification.clone())
				.filter(|Each| !Each.trim().is_empty())
				.unwrap_or_else(|| Rule.Justification().to_string());

			let Expires = Existing_Rule
				.map(|(_, Expires, _)| Expires.clone())
				.filter(|Each| !Each.trim().is_empty())
				.unwrap_or_else(|| Default_Expiry.to_string());

			Rules.insert(
				Rule.Name().to_string(),

				serde_json::json!({
					"Count": Counts.get(&Rule).copied().unwrap_or(0),
					"Expires": Expires,
					"Justification": Justification,
				}),
			);
		}

		let mut Sites:Vec<serde_json::Value> = Vec::new();

		for (Key, Findings) in &Current {
			for (Index, Finding) in Findings.iter().enumerate() {
				let Existing_Site = Allowed
					.get(Key)
					.and_then(|Entries| Entries.get(Index).copied());

				let Justification = Existing_Site
					.map(|Each| Each.Justification.clone())
					.filter(|Each| !Each.trim().is_empty())
					.unwrap_or_else(|| {
						format!(
							"Legacy allowance in {}: {}",

							Finding.Path,

							Finding.Rule.Justification()
						)
					});

				Sites.push(serde_json::json!({
					"Expires": Existing_Site
					.map(|Each| Each.Expires.clone())
					.filter(|Each| !Each.trim().is_empty())
					.unwrap_or_else(|| Default_Expiry.to_string()),
					"Fingerprint": Finding.Fingerprint,
					"Justification": Justification,
					"Line": Finding.Line,
					"Path": Finding.Path,
					"Rule": Finding.Rule.Name(),
				}));
			}
		}

		let Value = serde_json::json!({
			"Default_Expiry": Default_Expiry,
			"GeneratedBy": "Maintain Validate --Only silent-failure --UpdateBaseline",
			"Note": "Schema 2 removal-only site allowlist for the silent-failure ratchet. Each site carries Rule, Path, Line, a content Fingerprint, an explicit Justification and an explicit Expires calendar date (UTC). An unmatched or excess current finding fails even when aggregate counts are equal. --UpdateBaseline only shrinks buckets, refreshes Line locations and preserves existing justifications and expiries; it never adds new site fingerprints.",
			"Policy": "removal-only",
			"Rules": serde_json::Value::Object(Rules),
			"Schema": Baseline_Schema,
			"Sites": Sites,
		});

		match Write_JSON(&Baseline_Path, &Value) {
			Ok(()) => Out.Info("baseline updated", Baseline_Relative),

			Err(Error) => Out.Error("write ratchet baseline", &Error),
		}

		return Out;
	}

	let Some(Data) = &Existing else {
		Out.Error(
			"ratchet baseline",

			&format!(
				"{Baseline_Relative} is missing; run `Maintain Validate --Only silent-failure --UpdateBaseline` to seed the site allowlist"
			),
		);

		return Out;
	};

	for Rule in Rule::All {
		let Name = Rule.Name();

		let Some((Justification, Expires, Recorded_Count)) =
			Data.Rules.get(Name)

		else {
			Out.Error(
				"ratchet baseline",

				&format!(
					"rule {Name} is missing from {Baseline_Relative}; add an explicit justification, expiry and site allowlist"
				),
			);

			continue;
		};

		if Justification.trim().is_empty() {
			Out.Error(
				"ratchet baseline",

				&format!(
					"rule {Name} in {Baseline_Relative} has no explicit Justification; unexplained allowances are not allowed"
				),
			);
		}

		if !Is_ISO_Date(Expires) {
			Out.Error(
				"ratchet baseline",

				&format!(
					"rule {Name} in {Baseline_Relative} has no valid Expires (YYYY-MM-DD); unexplained allowances are not allowed"
				),
			);
		} else if Is_Expired(Expires, &Today) {
			Out.Error(
				&format!("ratchet {Name} expired"),

				&format!(
					"the baseline allowance for rule {Name} expired on {Expires} (today {Today}); burn down the sites or renew the expiry with an explicit justification"
				),
			);
		}

		let Site_Count =
			Data.Sites.iter().filter(|Each| Each.Rule == Rule).count();

		if *Recorded_Count != Site_Count {
			Out.Error(
				"ratchet baseline",

				&format!(
					"rule {Name} records Count {Recorded_Count} but {Site_Count} site entries exist in {Baseline_Relative}; run `Maintain Validate --Only silent-failure --UpdateBaseline` after removing debt"
				),
			);
		}
	}

	for Site in &Data.Sites {
		if Site.Justification.trim().is_empty() {
			Out.Error(
				"ratchet baseline",

				&format!(
					"site {}:{} ({}) in {Baseline_Relative} has no explicit Justification; unexplained allowances are not allowed",

					Site.Path,

					Site.Line,

					Site.Rule.Name()
				),
			);
		}

		if !Is_ISO_Date(&Site.Expires) {
			Out.Error(
				"ratchet baseline",

				&format!(
					"site {}:{} ({}) in {Baseline_Relative} has no valid Expires (YYYY-MM-DD)",

					Site.Path,

					Site.Line,

					Site.Rule.Name()
				),
			);
		} else if Is_Expired(&Site.Expires, &Today) {
			Out.Error(
				&format!("ratchet {} expired", Site.Rule.Name()),

				&format!(
					"the site allowance at {}:{} expired on {} (today {Today}); fix the site or renew the expiry with an explicit justification",

					Site.Path, Site.Line, Site.Expires
				),
			);
		}
	}

	let mut Regressed:BBTreeSet<Rule> = BBTreeSet::new();

	let mut Reduced:BBTreeSet<Rule> = BBTreeSet::new();

	for (Key, Findings) in &Current {
		let Allowed_Count = Allowed.get(Key).map(Vec::len).unwrap_or(0);

		if Findings.len() > Allowed_Count {
			Regressed.insert(Key.0);

			let Extra:Vec<String> = Findings
				.iter()
				.skip(Allowed_Count)
				.map(|Each| format!("{}:{}", Each.Path, Each.Line))
				.collect();

			Out.Error(
				&format!("ratchet {} regressed", Key.0.Name()),

				&format!(
					"{} occurrence(s) > baseline {} (+{}) in {} at fingerprint {}; {}; new site(s): {}",

					Findings.len(),

					Allowed_Count,

					Findings.len() - Allowed_Count,

					Key.1,

					Key.2,

					Key.0.Hint(),

					Sample(&Extra, 8)
				),
			);
		} else if Findings.len() < Allowed_Count {
			Reduced.insert(Key.0);

			Out.Info(
				&format!("ratchet {}", Key.0.Name()),

				&format!(
					"debt reduced in {}: {} < baseline {}; run `Maintain Validate --Only silent-failure --UpdateBaseline` to lock it in",

					Key.1,

					Findings.len(),

					Allowed_Count
				),
			);
		}
	}

	for (Key, Entries) in &Allowed {
		if !Current.contains_key(Key) {
			Reduced.insert(Key.0);

			Out.Info(
				&format!("ratchet {}", Key.0.Name()),

				&format!(
					"debt removed in {}: baseline allowance of {} site(s) is no longer present (fingerprint {}); run `Maintain Validate --Only silent-failure --UpdateBaseline` to lock it in",

					Key.1,

					Entries.len(),

					Key.2
				),
			);
		}
	}

	for Rule in Rule::All {
		if Regressed.contains(&Rule) || Reduced.contains(&Rule) {
			continue;
		}

		let Count = Counts.get(&Rule).copied().unwrap_or(0);

		if Count == Data.Sites.iter().filter(|Each| Each.Rule == Rule).count() {
			Out.Pass(
				&format!("ratchet {} unchanged ({Count})", Rule.Name()),

				"",
			);
		}
	}

	Out
}

// ---------------------------------------------------------------------------
// TypeScript / JavaScript (OXC AST)
// ---------------------------------------------------------------------------

fn Property_Key_Name(Key:&PropertyKey<'_>) -> Option<String> {

	match Key {
		PropertyKey::StaticIdentifier(Key) => Some(Key.name.to_string()),

		PropertyKey::StaticStringLiteral(Key) => {
			Key.value.as_str().map(str::to_string)
		},

		_ => None,
	}
}

fn Callee_Name(Callee:&Expression<'_>) -> Option<String> {

	match Callee {
		Expression::Identifier(Identifier) => Some(Identifier.name.to_string()),

		Expression::StaticMemberExpression(Member) => {
			Some(Member.property.name.to_string())
		},

		Expression::ComputedMemberExpression(Member) => {
			match &Member.expression {
				Expression::StringLiteral(Text) => {
					Text.value.as_str().map(str::to_string)
				},

				_ => None,
			}
		},

		Expression::ParenthesizedExpression(Paren) => {
			Callee_Name(&Paren.expression)
		},

		_ => None,
	}
}

fn Is_Disposal_Expression(Expression:&Expression<'_>) -> bool {

	match Expression {
		Expression::ChainExpression(Chain) => {
			match &Chain.expression {
				ChainElement::CallExpression(Call) => {
					Callee_Name(&Call.callee)
						.map(|Name| Is_Disposal_Name(&Name))
						.unwrap_or(false)
				},

				_ => false,
			}
		},

		Expression::ParenthesizedExpression(Paren) => {
			Is_Disposal_Expression(&Paren.expression)
		},

		Expression::AwaitExpression(Await) => {
			Is_Disposal_Expression(&Await.argument)
		},

		Expression::CallExpression(Call) => {
			Callee_Name(&Call.callee)
				.map(|Name| Is_Disposal_Name(&Name))
				.unwrap_or(false)
		},

		_ => false,
	}
}

fn Is_Standalone_Comment(Text:&str, Start:usize, End:usize) -> bool {

	let Line_Start =
		Text[..Start].rfind('\n').map(|Each| Each + 1).unwrap_or(0);

	let Line_End =
		Text[End..].find('\n').map(|Each| End + Each).unwrap_or(Text.len());

	Text[Line_Start..Start].trim().is_empty()

		&& Text[End..Line_End].trim().is_empty()
}

fn Is_Noop_Statement(Statement:&Statement<'_>) -> bool {

	match Statement {
		Statement::EmptyStatement(_) => true,

		Statement::ReturnStatement(Return) => {
			match &Return.argument {
				None => true,

				Some(Expression::Identifier(Identifier)) => {
					Identifier.name.as_str() == "undefined"
				},

				_ => false,
			}
		},

		Statement::ContinueStatement(_)

		| Statement::BreakStatement(_)

		| Statement::DebuggerStatement(_) => true,

		Statement::ExpressionStatement(Expression) => {
			match &Expression.expression {
				Expression::Identifier(_) => true,

				Expression::UnaryExpression(Unary) => {
					matches!(
						&Unary.argument,

						Expression::Identifier(_)
							| Expression::StaticMemberExpression(_)
					)
				},

				_ => false,
			}
		},

		Statement::BlockStatement(Block) => {
			Classify_Catch_Statements(&Block.body) != Catch_Class::Other
		},

		_ => false,
	}
}

fn Classify_Catch_Statements(Statements:&[Statement<'_>]) -> Catch_Class {

	let mut Any = false;

	let mut All_Noop = true;

	for Statement in Statements {
		if matches!(Statement, Statement::EmptyStatement(_)) {
			continue;
		}

		Any = true;

		if !Is_Noop_Statement(Statement) {
			All_Noop = false;
		}
	}

	if !Any {
		Catch_Class::Empty
	} else if All_Noop {
		Catch_Class::Swallow_Only
	} else {
		Catch_Class::Other
	}
}

fn Is_Disposal_Block(Block:&BlockStatement<'_>) -> bool {

	!Block.body.is_empty()

		&& Block.body.iter().all(|Statement| {
			matches!(
				Statement,

				Statement::ExpressionStatement(Expression)
					if Is_Disposal_Expression(&Expression.expression)
			)
		})
}

struct Silent_TypeScript_Visitor<'t> {

	Relative:String,

	Text:&'t str,

	Comments:Vec<Comment_Info>,

	Functions:Vec<String>,

	Findings:Vec<Finding>,
}

impl<'t> Silent_TypeScript_Visitor<'t> {

	fn Add(&mut self, Rule:Rule, Offset:usize, Detail:&str) {
		let Line = Line_At(self.Text, Offset);

		let Line_Text =
			self.Text.lines().nth(Line.saturating_sub(1)).unwrap_or("");

		let Fingerprint = Site_Fingerprint(Rule, &self.Relative, Line_Text);

		self.Findings.push(Finding {
			Rule,

			Path:self.Relative.clone(),

			Line,

			Detail:Detail.to_string(),

			Fingerprint,
		});
	}

	fn Marker_In_Span(&self, From:usize, To:usize) -> bool {
		self.Comments.iter().any(|Comment| {
			Comment.Start >= From
				&& Comment.End <= To
				&& Is_Justified_Marker(&Comment.Value)
		})
	}

	fn Marker_Near_Before(&self, Offset:usize) -> bool {
		let Line = Line_At(self.Text, Offset);

		self.Comments.iter().any(|Comment| {
			Comment.End <= Offset
				&& Is_Justified_Marker(&Comment.Value)

				&& Line_At(self.Text, Comment.End) + 1 == Line
				&& Is_Standalone_Comment(self.Text, Comment.Start, Comment.End)
		})
	}

	fn Is_Disposal_Context(&self) -> bool {
		self.Functions.iter().any(|Name| Is_Disposal_Name(Name))
	}
}

impl<'a, 't> Visit<'a> for Silent_TypeScript_Visitor<'t> {

	fn visit_function(&mut self, It:&Function<'a>, Flags:ScopeFlags) {
		let Pushed = It.id.as_ref().map(|ID| ID.name.to_string());

		if let Some(Name) = &Pushed {
			self.Functions.push(Name.clone());
		}

		walk::walk_function(self, It, Flags);

		if Pushed.is_some() {
			self.Functions.pop();
		}
	}

	fn visit_method_definition(&mut self, It:&MethodDefinition<'a>) {
		let Name = Property_Key_Name(&It.key);

		if let Some(Name) = &Name {
			self.Functions.push(Name.clone());
		}

		walk::walk_method_definition(self, It);

		if Name.is_some() {
			self.Functions.pop();
		}
	}

	fn visit_variable_declarator(&mut self, It:&VariableDeclarator<'a>) {
		let Pushed = match (&It.id, &It.init) {
			(
				BindingPattern::BindingIdentifier(ID),

				Some(
					Expression::ArrowFunctionExpression(_)
					| Expression::FunctionExpression(_),
				),
			) => Some(ID.name.to_string()),

			_ => None,
		};

		if let Some(Name) = &Pushed {
			self.Functions.push(Name.clone());
		}

		walk::walk_variable_declarator(self, It);

		if Pushed.is_some() {
			self.Functions.pop();
		}
	}

	fn visit_object_property(&mut self, It:&ObjectProperty<'a>) {
		let Pushed = match &It.value {
			Expression::ArrowFunctionExpression(_)

			| Expression::FunctionExpression(_) => Property_Key_Name(&It.key),

			_ => None,
		};

		if let Some(Name) = &Pushed {
			self.Functions.push(Name.clone());
		}

		walk::walk_object_property(self, It);

		if Pushed.is_some() {
			self.Functions.pop();
		}
	}

	fn visit_try_statement(&mut self, It:&TryStatement<'a>) {
		if let Some(Handler) = &It.handler {
			let Class = Classify_Catch_Statements(&Handler.body.body);

			if Class != Catch_Class::Other {
				let Justified = self.Marker_In_Span(
					Handler.span.start as usize,

					Handler.span.end as usize,
				) || self.Comments.iter().any(|Comment| {
					Comment.End <= Handler.span.start as usize
						&& Comment.Start >= It.block.span.end as usize
						&& Is_Justified_Marker(&Comment.Value)
				}) || self.Is_Disposal_Context()

					|| Is_Disposal_Block(&It.block);

				if !Justified {
					match Class {
						Catch_Class::Empty => {
							self.Add(
								Rule::Empty_Catch,

								Handler.span.start as usize,

								"empty catch body",
							)
						},

						Catch_Class::Swallow_Only => {
							self.Add(
								Rule::Swallow_Only_Catch,

								Handler.span.start as usize,

								"catch body only swallows",
							)
						},

						Catch_Class::Other => {},
					}
				}
			}
		}

		walk::walk_try_statement(self, It);
	}

	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if let Some(Receiver) = match &It.callee {
			Expression::StaticMemberExpression(Member)

				if Member.property.name.as_str() == "catch" =>
			{
				Some(&Member.object)
			},

			Expression::ComputedMemberExpression(Member) => {
				match &Member.expression {
					Expression::StringLiteral(Text)

						if Text.value.as_str() == Some("catch") =>
					{
						Some(&Member.object)
					},

					_ => None,
				}
			},

			_ => None,
		} {
			match It.arguments.first() {
				Some(Argument::ArrowFunctionExpression(Arrow)) => {
					if let ArrowFunctionBody::FunctionBody(Body) = &Arrow.body {
						self.Check_Promise_Handler(
							&Body.statements,

							Arrow.span.start as usize,

							Arrow.span.end as usize,

							Receiver,
						);
					}
				},

				Some(Argument::FunctionExpression(Function)) => {
					if let Some(Body) = &Function.body {
						self.Check_Promise_Handler(
							&Body.statements,

							Function.span.start as usize,

							Function.span.end as usize,

							Receiver,
						);
					}
				},

				_ => {},
			}
		}

		walk::walk_call_expression(self, It);
	}
}

impl Silent_TypeScript_Visitor<'_> {

	fn Check_Promise_Handler(
		&mut self,

		Statements:&[Statement<'_>],

		Start:usize,

		End:usize,

		Receiver:&Expression<'_>,
	) {
		if Classify_Catch_Statements(Statements) == Catch_Class::Other {
			return;
		}

		let Justified = self.Marker_In_Span(Start, End)

			|| self.Marker_Near_Before(Start)

			|| self.Is_Disposal_Context()

			|| Is_Disposal_Expression(Receiver);

		if !Justified {
			self.Add(
				Rule::Promise_Catch_Swallow,

				Start,

				".catch handler only swallows",
			);
		}
	}
}

/// Scan one TypeScript/JavaScript source text with OXC and return findings.
pub fn Scan_TypeScript(
	Relative:&str,

	Text:&str,
) -> Result<Vec<Finding>, String> {

	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::File::Fn(&Allocator, Text, Relative);

	if !Parsed.diagnostics.is_empty() {
		return Err(
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).join("; ")
		);
	}

	let Comments:Vec<Comment_Info> = Parsed
		.program
		.comments
		.iter()
		.map(|Comment| {
			let Start = Comment.span.start as usize;

			let End = Comment.span.end as usize;

			Comment_Info {
				Start,

				End,

				Value:Text.get(Start..End).unwrap_or("").to_string(),
			}
		})
		.collect();

	let mut Visitor = Silent_TypeScript_Visitor {
		Relative:Relative.to_string(),

		Text,

		Comments,

		Functions:Vec::new(),

		Findings:Vec::new(),
	};

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Visitor);

	Ok(Visitor.Findings)
}

// ---------------------------------------------------------------------------
// Rust (syn validation + proc_macro2 token trees)
// ---------------------------------------------------------------------------

fn Token_Line(Token:&TokenTree) -> usize {

	match Token {
		TokenTree::Group(Group) => Group.span().start().line,

		TokenTree::Ident(Ident) => Ident.span().start().line,

		TokenTree::Punct(Punct) => Punct.span().start().line,

		TokenTree::Literal(Literal) => Literal.span().start().line,
	}
}

fn Flatten_Token_Text(Tokens:&[TokenTree]) -> String {

	let mut Out = String::new();

	for Token in Tokens {
		match Token {
			TokenTree::Group(Group) => {
				let (Open, Close) = match Group.delimiter() {
					Delimiter::Parenthesis => ("(", ")"),

					Delimiter::Bracket => ("[", "]"),

					Delimiter::Brace => ("{", "}"),

					Delimiter::None => ("", ""),
				};

				let Inner:Vec<TokenTree> = Group.stream().into_iter().collect();

				Out.push_str(Open);

				Out.push_str(&Flatten_Token_Text(&Inner));

				Out.push_str(Close);
			},

			TokenTree::Ident(Ident) => Out.push_str(&Ident.to_string()),

			TokenTree::Punct(Punct) => Out.push(Punct.as_char()),

			TokenTree::Literal(Literal) => Out.push_str(&Literal.to_string()),
		}
	}

	Out
}

fn Compute_Test_Ranges(Tokens:&[TokenTree]) -> Vec<(usize, usize)> {

	let mut Ranges:Vec<(usize, usize)> = Vec::new();

	for (Index, Token) in Tokens.iter().enumerate() {
		if let TokenTree::Punct(Punct) = Token {
			if Punct.as_char() == '#' {
				if let Some(TokenTree::Group(Attribute)) = Tokens.get(Index + 1)

				{
					if Attribute.delimiter() == Delimiter::Bracket {
						let Inner:Vec<TokenTree> =
							Attribute.stream().into_iter().collect();

						let Text = Flatten_Token_Text(&Inner)
							.chars()
							.filter(|Each| !Each.is_whitespace())
							.collect::<String>();

						if Text == "test"
							|| (Text.starts_with("cfg(")
								&& Text.contains("test")
								&& !Text.starts_with("cfg(not("))

						{
							for Candidate in Tokens.iter().skip(Index + 2) {
								match Candidate {
									TokenTree::Group(Group)

										if Group.delimiter()

											== Delimiter::Brace =>
									{
										Ranges.push((
											Token_Line(Token),

											Group.span().end().line,
										));

										break;
									},

									TokenTree::Punct(Punct)

										if Punct.as_char() == ';' =>
									{
										break;
									},

									_ => {},
								}
							}
						}
					}
				}
			}
		}

		if let TokenTree::Group(Group) = Token {
			Ranges.extend(Compute_Test_Ranges(&{
				let Eliminated:Vec<TokenTree> =
					Group.stream().into_iter().collect();

				Eliminated
			}));
		}
	}

	Ranges
}

fn In_Test_Range(Line:usize, Ranges:&[(usize, usize)]) -> bool {

	Ranges.iter().any(|(Start, End)| Line >= *Start && Line <= *End)
}

fn Marker_Near_Line(Lines:&[&str], Line:usize) -> bool {

	let Start = Line.saturating_sub(2);

	for Candidate in Start..=Line {
		if let Some(Text) = Lines.get(Candidate.saturating_sub(1)) {
			if Is_Justified_Marker(Text) {
				return true;
			}
		}
	}

	// A justified marker comment may be wrapped over several comment lines;
	// join the contiguous comment block immediately above the site so the
	// phrase still matches when a formatter reflowed it.
	let mut Index = Line.saturating_sub(1);

	let mut Block = String::new();

	while Index > 0 {
		Index -= 1;

		let Some(Text) = Lines.get(Index) else {
			break;
		};

		let Trimmed = Text.trim();

		if Trimmed.is_empty() {
			break;
		}

		if !(Trimmed.starts_with("//")
			|| Trimmed.starts_with("/*")
			|| Trimmed.starts_with('*'))

		{
			break;
		}

		Block.insert_str(0, &format!("{Trimmed} "));
	}

	!Block.is_empty() && Is_Justified_Marker(&Block)
}

fn Is_Assign_Punct(Tokens:&[TokenTree], Index:usize) -> bool {

	let Some(TokenTree::Punct(Punct)) = Tokens.get(Index) else {
		return false;
	};

	if Punct.as_char() != '=' {
		return false;
	}

	!matches!(
		Tokens.get(Index + 1),

		Some(TokenTree::Punct(Next))
			if Next.as_char() == '=' || Next.as_char() == '>'
	)
}

fn Is_Call_Like_Tokens(Tokens:&[TokenTree]) -> bool {

	for (Index, Token) in Tokens.iter().enumerate() {
		match Token {
			TokenTree::Punct(Punct) if Punct.as_char() == '?' => return true,

			TokenTree::Punct(Punct) if Punct.as_char() == '.' => {
				if let Some(TokenTree::Ident(Next)) = Tokens.get(Index + 1) {
					if Next.to_string() == "await" {
						return true;
					}
				}
			},

			TokenTree::Group(Group) => {
				match Group.delimiter() {
					Delimiter::Parenthesis => {
						if match Index
							.checked_sub(1)
							.and_then(|At| Tokens.get(At))

						{
							Some(TokenTree::Ident(_))

							| Some(TokenTree::Group(_)) => true,

							Some(TokenTree::Punct(Punct)) => {
								matches!(Punct.as_char(), '!' | '>' | ')' | ']')
							},

							_ => false,
						} {
							return true;
						}
					},

					Delimiter::Brace | Delimiter::Bracket => {
						if Is_Call_Like_Tokens(&{
							let Eliminated:Vec<TokenTree> =
								Group.stream().into_iter().collect();

							Eliminated
						}) {
							return true;
						}
					},

					Delimiter::None => {},
				}
			},

			_ => {},
		}
	}

	false
}

fn Is_Disposal_Rhs(Tokens:&[TokenTree]) -> bool {

	for (Index, Token) in Tokens.iter().enumerate() {
		let TokenTree::Ident(Ident) = Token else {
			continue;
		};

		if !Is_Disposal_Name(&Ident.to_string()) {
			continue;
		}

		let mut Probe = Index + 1;

		while matches!(
			Tokens.get(Probe),

			Some(TokenTree::Punct(Punct)) if Punct.as_char() == '?' || Punct.as_char() == '.'
		) {
			Probe += 1;
		}

		if matches!(
			Tokens.get(Probe),

			Some(TokenTree::Group(Group)) if Group.delimiter() == Delimiter::Parenthesis
		) {
			return true;
		}

		if matches!(
			(Tokens.get(Probe), Tokens.get(Probe + 1)),

			(
				Some(TokenTree::Punct(Punct)),

				Some(TokenTree::Group(Group)),
			) if Punct.as_char() == '!' && Group.delimiter() == Delimiter::Parenthesis
		) {
			return true;
		}
	}

	false
}

fn Tokens_Contain_Sink(Tokens:&[TokenTree]) -> bool {

	for Token in Tokens {
		match Token {
			TokenTree::Ident(Ident) => {
				if Sink_Idents
					.iter()
					.any(|Sink| *Sink == Ident.to_string().as_str())

				{
					return true;
				}
			},

			TokenTree::Group(Group) => {
				if Tokens_Contain_Sink(&{
					let Eliminated:Vec<TokenTree> =
						Group.stream().into_iter().collect();

					Eliminated
				}) {
					return true;
				}
			},

			_ => {},
		}
	}

	false
}

fn Scan_Rust_List(
	Tokens:&[TokenTree],

	Relative:&str,

	Lines:&[&str],

	Test_Ranges:&[(usize, usize)],

	Findings:&mut Vec<Finding>,
) {

	let Add =
		|Findings:&mut Vec<Finding>, Rule:Rule, Line:usize, Detail:&str| {
			if In_Test_Range(Line, Test_Ranges) {
				return;
			}

			let Fingerprint = Site_Fingerprint(
				Rule,

				Relative,

				Lines.get(Line.saturating_sub(1)).copied().unwrap_or(""),
			);

			Findings.push(Finding {
				Rule,

				Path:Relative.to_string(),

				Line,

				Detail:Detail.to_string(),

				Fingerprint,
			});
		};

	for (Index, Token) in Tokens.iter().enumerate() {
		let TokenTree::Ident(Ident) = Token else {
			continue;
		};

		let Name = Ident.to_string();

		if Name == "let" {
			let Some(TokenTree::Ident(Next)) = Tokens.get(Index + 1) else {
				continue;
			};

			if Next.to_string() != "_" {
				continue;
			}

			let mut Assign = Index + 2;

			if matches!(
				Tokens.get(Assign),

				Some(TokenTree::Punct(Punct)) if Punct.as_char() == ':'
			) {
				Assign += 1;

				while Assign < Tokens.len()

					&& !matches!(
						Tokens.get(Assign),

						Some(TokenTree::Punct(Punct)) if Punct.as_char() == ';'
					)

					&& !Is_Assign_Punct(Tokens, Assign)

				{
					Assign += 1;
				}
			}

			if Is_Assign_Punct(Tokens, Assign) {
				let mut Cursor = Assign + 1;

				let mut Rhs:Vec<TokenTree> = Vec::new();

				while Cursor < Tokens.len()

					&& !matches!(
						Tokens.get(Cursor),

						Some(TokenTree::Punct(Punct)) if Punct.as_char() == ';'
					) {
					Rhs.push(Tokens[Cursor].clone());

					Cursor += 1;
				}

				let Line = Token_Line(Token);

				if !Rhs.is_empty()

					&& Is_Call_Like_Tokens(&Rhs)

					&& !Is_Disposal_Rhs(&Rhs)

					&& !Marker_Near_Line(Lines, Line)

				{
					Add(
						Findings,

						Rule::Let_Underscore_Call,

						Line,

						"let _ = call-like discard",
					);
				}
			}
		}

		if Name == "Best_Effort" {
			let Previous = Index.checked_sub(1).and_then(|At| Tokens.get(At));

			let Is_Definition = matches!(
				Previous,

				Some(TokenTree::Ident(Previous))
					if Previous.to_string() == "shape"
						|| Previous.to_string() == "fn"
			);

			let mut Cursor = Index + 1;

			if matches!(
				Tokens.get(Cursor),

				Some(TokenTree::Punct(Punct)) if Punct.as_char() == '!'
			) {
				Cursor += 1;
			}

			if let Some(TokenTree::Group(Group)) = Tokens.get(Cursor) {
				if !Is_Definition && Group.delimiter() == Delimiter::Parenthesis
				{
					let Inner:Vec<TokenTree> =
						Group.stream().into_iter().collect();

					let Line = Token_Line(Token);

					if !Tokens_Contain_Sink(&Inner)

						&& !Marker_Near_Line(Lines, Line)

					{
						Add(
							Findings,

							Rule::Best_Effort_Silent,

							Line,

							"Best_Effort handler has no diagnostic sink",
						);
					}
				}
			}
		}
	}

	for Token in Tokens {
		if let TokenTree::Group(Group) = Token {
			Scan_Rust_List(
				&{
					let Eliminated:Vec<TokenTree> =
						Group.stream().into_iter().collect();

					Eliminated
				},

				Relative,

				Lines,

				Test_Ranges,

				Findings,
			);
		}
	}
}

/// Scan one Rust source text through syn's token tree lexer and return
/// findings.
pub fn Scan_Rust(Relative:&str, Text:&str) -> Result<Vec<Finding>, String> {

	let Tokens:TokenStream = Text
		.parse::<TokenStream>()
		.map_err(|Error| format!("{Relative}: {Error}"))?;

	let List:Vec<TokenTree> = Tokens.into_iter().collect();

	let Test_Ranges = Compute_Test_Ranges(&List);

	let mut Findings:Vec<Finding> = Vec::new();

	Scan_Rust_List(
		&List,

		Relative,

		&{
			let Eliminated:Vec<&str> = Text.lines().collect();

			Eliminated
		},

		&Test_Ranges,

		&mut Findings,
	);

	Ok(Findings)
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn justified_markers_cover_disposal_and_expected_failures() {
		assert!(Is_Justified_Marker(
			"swallow-policy: justified idempotent dispose"
		));

		assert!(Is_Justified_Marker("already closed; cleanup only"));

		assert!(!Is_Justified_Marker("ignore this failure"));
	}

	#[test]
	fn disposal_names_match_idempotent_actions_only() {
		assert!(Is_Disposal_Name("dispose"));

		assert!(Is_Disposal_Name("RemoveFile"));

		assert!(!Is_Disposal_Name("registerSCMProvider"));

		assert!(!Is_Disposal_Name("Insert"));
	}

	#[test]
	fn typescript_flags_empty_and_swallow_only_catches_but_not_diagnostic_ones()

	{
		let Findings = Scan_TypeScript(
			"Fixture.ts",

			r#"
			function Sample() {
			try { Run(); } catch {}
			try { Run(); } catch (Error) { /* ignore */ }
			try { Run(); } catch (Error) { return; }
			try { Run(); } catch (Failure) { RecordDiagnostic("x", String(Failure)); }
			try { Run(); } catch (Failure) { throw Failure; }
			try { Disposable.dispose(); } catch {}
			try { Run(); } catch { /* swallow-policy: justified idempotent cleanup */ }
			Run().catch(() => {});
			Run().catch((Failure) => RecordDiagnostic("x", String(Failure)));
			}
		"#,
		)
		.expect("OXC parses");

		let Rules:Vec<Rule> = Findings.iter().map(|Each| Each.Rule).collect();

		assert!(Rules.contains(&Rule::Empty_Catch));

		assert!(Rules.contains(&Rule::Swallow_Only_Catch));

		assert!(Rules.contains(&Rule::Promise_Catch_Swallow));

		assert_eq!(
			Rules.iter().filter(|Each| **Each == Rule::Empty_Catch).count(),

			2
		);

		assert_eq!(Findings.len(), 4, "{Findings:?}");
	}

	#[test]
	fn rust_flags_call_like_let_discards_and_silent_best_effort_in_macro_bodies()

	 {
		let Findings = Scan_Rust(
			"Fixture.rs",

			r#"
			fn Sample(Value: Result<u8, u8>) {
				let _ = Value;
				let _ = Send(Value);
				let _ = Entry.Repository?.dispose?.();
				// swallow-policy: justified idempotent cleanup
				let _ = Close(Value);
				M!(Send(Value).await |> Best_Effort(|Error| dev_log!("{}", Error)));
				M!(Send(Value).await |> Best_Effort(|_| {}));
			}
		"#,
		)
		.expect("tokens parse");

		let Rules:Vec<Rule> = Findings.iter().map(|Each| Each.Rule).collect();

		assert_eq!(
			Rules
				.iter()
				.filter(|Each| **Each == Rule::Let_Underscore_Call)
				.count(),

			1
		);

		assert_eq!(
			Rules
				.iter()
				.filter(|Each| **Each == Rule::Best_Effort_Silent)
				.count(),

			1
		);

		assert_eq!(Findings.len(), 2, "{Findings:?}");
	}

	#[test]
	fn site_fingerprints_are_content_stable_and_whitespace_normalized() {
		let First = Site_Fingerprint(
			Rule::Empty_Catch,

			"Element/Sky/Source/A.ts",

			"} catch {}",
		);

		let Spaced = Site_Fingerprint(
			Rule::Empty_Catch,

			"Element/Sky/Source/A.ts",

			"    }   catch {}   ",
		);

		let Other_File = Site_Fingerprint(
			Rule::Empty_Catch,

			"Element/Sky/Source/B.ts",

			"} catch {}",
		);

		let Other_Line = Site_Fingerprint(
			Rule::Empty_Catch,

			"Element/Sky/Source/A.ts",

			"} catch { return; }",
		);

		assert_eq!(First, Spaced);

		assert_ne!(First, Other_File);

		assert_ne!(First, Other_Line);

		assert_eq!(First.len(), 16);
	}

	#[test]
	fn expiry_dates_require_iso_shape_and_reject_past_days() {
		assert!(Is_ISO_Date("2027-06-30"));

		assert!(!Is_ISO_Date("2027-6-30"));

		assert!(!Is_ISO_Date("2027-13-01"));

		assert!(!Is_ISO_Date(""));

		assert!(!Is_Expired("2027-06-30", "2027-06-30"));

		assert!(!Is_Expired("2027-06-30", "2026-12-28"));

		assert!(Is_Expired("2026-12-27", "2026-12-28"));
	}

	#[test]
	fn site_ratchet_rejects_same_count_relocation_and_only_shrinks() {
		let Fixture = std::env::temp_dir().join(format!(
			"land-silent-failure-{}-{}",

			std::process::id(),

			std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|Each| Each.as_nanos())
				.unwrap_or(0)
		));

		let Source_Directory = Fixture.join("Element/Sky/Source");

		std::fs::create_dir_all(&Source_Directory).expect("fixture directory");

		let Sample = Source_Directory.join("Sample.ts");

		std::fs::write(
			&Sample,

			"try { Run(); } catch {}\ntry { Open(); } catch {}\n",
		)
		.expect("fixture source");

		let Options = Options::ValidateModelOptionsRow {
			Root:Some(Fixture.clone()),
			..Options::ValidateModelOptionsRow::default()
		};

		let Update = Options::ValidateModelOptionsRow {
			Root:Some(Fixture.clone()),

			Update_Baseline:true,
			..Options::ValidateModelOptionsRow::default()
		};

		assert!(
			Run(&Options).Counts().Error > 0,

			"a missing baseline must fail"
		);

		let Seeded = Run(&Update);

		assert_eq!(Seeded.Counts().Error, 0, "{:?}", Seeded.Results);

		let Clean = Run(&Options);

		assert_eq!(Clean.Counts().Error, 0, "{:?}", Clean.Results);

		std::fs::write(
			&Sample,

			"try { Run(); } catch {}\ntry { Changed(); } catch {}\n",
		)
		.expect("relocated source");

		let Relocated = Run(&Options);

		assert!(
			Relocated.Counts().Error > 0,

			"same-count relocation must fail: {:?}",

			Relocated.Results
		);

		let Refused = Run(&Update);

		assert!(
			Refused.Counts().Error > 0,

			"update must refuse to add a new site: {:?}",

			Refused.Results
		);

		std::fs::write(&Sample, "try { Run(); } catch {}\n")
			.expect("reduced source");

		let Reduced = Run(&Options);

		assert_eq!(Reduced.Counts().Error, 0, "{:?}", Reduced.Results);

		assert!(Reduced.Counts().Info > 0, "debt reduction must be reported");

		let Shrunk = Run(&Update);

		assert_eq!(Shrunk.Counts().Error, 0, "{:?}", Shrunk.Results);

		let Locked = Run(&Options);

		assert_eq!(Locked.Counts().Error, 0, "{:?}", Locked.Results);

		std::fs::write(
			&Sample,

			"try { Run(); } catch {}\ntry { Open(); } catch {}\n",
		)
		.expect("regrown source");

		let Regrown = Run(&Options);

		assert!(
			Regrown.Counts().Error > 0,

			"a removed site cannot be added back: {:?}",

			Regrown.Results
		);

		let Baseline_Text =
			std::fs::read_to_string(Fixture.join(Baseline_Relative))
				.expect("baseline readable");

		std::fs::write(
			Fixture.join(Baseline_Relative),

			&Baseline_Text.replace(
				"\"Expires\": \"2027-06-30\"",

				"\"Expires\": \"2000-01-01\"",
			),
		)
		.expect("expired baseline");

		let Expired = Run(&Options);

		assert!(
			Expired.Counts().Error > 0,

			"an expired allowance must fail: {:?}",

			Expired.Results
		);

		let mut Unjustified_Value:serde_json::Value =
			serde_json::from_str(&Baseline_Text).expect("baseline JSON");

		Unjustified_Value["Sites"][0]["Justification"] = serde_json::json!("");

		std::fs::write(
			Fixture.join(Baseline_Relative),

			serde_json::to_string_pretty(&Unjustified_Value)
				.expect("unjustified baseline JSON"),
		)
		.expect("unjustified baseline");

		let Unjustified = Run(&Options);

		assert!(
			Unjustified.Counts().Error > 0,

			"a site without justification must fail: {:?}",

			Unjustified.Results
		);

		let _ = std::fs::remove_dir_all(&Fixture);
	}
}

use std::{
	path::Path,
	time::{SystemTime, UNIX_EPOCH},
};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use proc_macro2::{Delimiter, TokenStream, TokenTree};

use Syntactic::TypeScript::{
	Oxc::{
		Ast::ast::{
			Argument,
			ArrowFunctionBody,
			BindingPattern,
			BlockStatement,
			CallExpression,
			ChainElement,
			Expression,
			Function,
			MethodDefinition,
			ObjectProperty,
			PropertyKey,
			Statement,
			TryStatement,
			VariableDeclarator,
		},
		Syntax::scope::ScopeFlags,
	},
	Traverse::{Visit, walk},
};

use ::ValidateModel::{
	Options,
	Report,
	Repository::{
		Is_Directory,
		Is_File,
		Line_At,
		Read_JSON,
		Read_Text,
		Relative_To,
		Sample,
		Walk,
		Walk_Options,
		Write_JSON,
	},
};
