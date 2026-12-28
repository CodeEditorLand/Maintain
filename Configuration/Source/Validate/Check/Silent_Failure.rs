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
//!     source line/preceding two lines carry a marker comment.
//! - Scope is the first-party bridge/installer trees: `Element/Sky/Source`,
//!   `Element/Cocoon/Source`, `Element/Wind/Source`,
//!   `Element/Common/TypeScript` for TS/JS; `Substrate/Hosted/Source`,
//!   `Substrate/Factory/Source`, and Mountain `IPC`, `RPC`, `Track`, `RunTime`,
//!   `Environment/Transport`, `Environment/Interface` for Rust. Tests,
//!   fixtures, generated output, vendored code and documentation are excluded.
//! - Ratchet: the baseline at
//!   `Element/Maintain/Configuration/Validate/Baseline/silent-failure.json`
//!   holds one count and one explicit `Justification` per rule. A count above
//!   the baseline is an `Error`; a lower count is `Info` progress; an equal
//!   count is a `Pass`. A missing baseline, a missing rule, or a rule without a
//!   non-empty justification is an `Error`. Only `--UpdateBaseline` writes, and
//!   it preserves the rule justifications from this file.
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
//! - Counts are per rule; the ratchet catches aggregate regressions, not a
//!   same-count relocation between files. Samples in the regression row point
//!   at the current debt.
//! - A file that cannot be parsed is a `Warning` and is skipped, never silently
//!   treated as clean.

/// Relative path of the silent-failure ratchet baseline.
pub const Baseline_Relative:&str =
	"Element/Maintain/Configuration/Validate/Baseline/silent-failure.json";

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
const Ignore_Dirs:&[&str] = &[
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
	"ToMountain",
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

	Justification_Phrases.iter().any(|Phrase| Lower.contains(Phrase))
}

/// Whether a callee/function name is an idempotent disposal action.
pub fn Is_Disposal_Name(Name:&str) -> bool {
	let Lower = Name.to_lowercase();

	Disposal_Verbs.iter().any(|Verb| Lower.starts_with(Verb))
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

		Ignore_Dirs,

		Ignore_File:Some(&Ignore_TypeScript),

		Max_Bytes:None,
	};

	for Root_Relative in TS_Roots {
		let Start = Root.join(Root_Relative);

		if !Is_Directory(&Start) {
			continue;
		}

		for File in Walk(&Start, &TypeScript_Options) {
			let Relative = Relative_To(Root, &File);

			match Read_Text(&File) {
				Ok(Text) => {
					Result.TypeScript_Files += 1;

					match Scan_TypeScript(&Relative, &Text) {
						Ok(Found) => Result.Findings.extend(Found),

						Err(Error) => {
							Result.Warnings.push(format!("{Relative}: {Error}"))
						},
					}
				},

				Err(Error) => Result.Warnings.push(Error),
			}
		}
	}

	let Ignore_Rust = |Name:&str| Is_Test_Rust(Name);

	let Rust_Options = Walk_Options {
		Extensions:Some(&[".rs"]),

		Ignore_Dirs,

		Ignore_File:Some(&Ignore_Rust),

		Max_Bytes:None,
	};

	for Root_Relative in Rust_Roots {
		let Start = Root.join(Root_Relative);

		if !Is_Directory(&Start) {
			continue;
		}

		for File in Walk(&Start, &Rust_Options) {
			let Relative = Relative_To(Root, &File);

			match Read_Text(&File) {
				Ok(Text) => {
					Result.Rust_Files += 1;

					if let Err(Error) = syn::parse_file(&Text) {
						Result.Warnings.push(format!(
							"{Relative}: syn parse validation: {Error}"
						));
					}

					match Scan_Rust(&Relative, &Text) {
						Ok(Found) => Result.Findings.extend(Found),

						Err(Error) => {
							Result.Warnings.push(format!("{Relative}: {Error}"))
						},
					}
				},

				Err(Error) => Result.Warnings.push(Error),
			}
		}
	}

	Result
}

/// Run the silent-failure ratchet; returns a report.
pub fn Run(Options:&Options::Struct) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("silent-failure");

	let Baseline_Path = Root.join(Baseline_Relative);

	let Scanned = Scan(&Root);

	for Warning in &Scanned.Warnings {
		Out.Warn("parse skipped", Warning);
	}

	let mut Counts:BTreeMap<Rule, usize> = BTreeMap::new();

	let mut Samples:BTreeMap<Rule, Vec<String>> = BTreeMap::new();

	for Finding in &Scanned.Findings {
		*Counts.entry(Finding.Rule).or_insert(0) += 1;

		let Entry = Samples.entry(Finding.Rule).or_default();

		if Entry.len() < 8 {
			Entry.push(format!("{}:{}", Finding.Path, Finding.Line));
		}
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

	if Options.Update_Baseline {
		let mut Rules = serde_json::Map::new();

		for Rule in Rule::All {
			Rules.insert(
				Rule.Name().to_string(),
				serde_json::json!({
					"Count": Counts.get(&Rule).copied().unwrap_or(0),
					"Justification": Rule.Justification(),
				}),
			);
		}

		let Value = serde_json::json!({
			"GeneratedBy": "Maintain Validate --Only silent-failure --UpdateBaseline",
			"Note": "Per-rule counts for the silent-failure ratchet. Each entry carries an explicit justification; a count above baseline fails, a lower count is progress and --UpdateBaseline locks it in.",
			"Schema": 1,
			"Rules": serde_json::Value::Object(Rules),
		});

		match Write_JSON(&Baseline_Path, &Value) {
			Ok(()) => Out.Info("baseline updated", Baseline_Relative),

			Err(Error) => Out.Error("write ratchet baseline", &Error),
		}

		return Out;
	}

	let mut Baseline:BTreeMap<String, (usize, String)> = BTreeMap::new();

	if Is_File(&Baseline_Path) {
		match Read_JSON(&Baseline_Path) {
			Ok(Value) => {
				if let Some(Rules) =
					Value.get("Rules").and_then(serde_json::Value::as_object)
				{
					for (Name, Entry) in Rules {
						let Count = Entry
							.get("Count")
							.and_then(serde_json::Value::as_u64)
							.map(|Each| Each as usize);

						let Justification = Entry
							.get("Justification")
							.and_then(serde_json::Value::as_str)
							.unwrap_or("")
							.to_string();

						match Count {
							Some(Count) => {
								Baseline.insert(
									Name.clone(),
									(Count, Justification),
								);
							},

							None => {
								Out.Error(
									"parse ratchet baseline",
									&format!(
										"{Baseline_Relative}: rule {Name} has no integer Count"
									),
								)
							},
						}
					}
				} else {
					Out.Error(
						"parse ratchet baseline",
						&format!("{Baseline_Relative} has no `Rules` object"),
					);
				}
			},

			Err(Error) => Out.Error("parse ratchet baseline", &Error),
		}
	} else {
		Out.Error(
			"ratchet baseline",
			&format!(
				"{Baseline_Relative} is missing; run `Maintain Validate --Only silent-failure --UpdateBaseline`"
			),
		);
	}

	for Rule in Rule::All {
		let Count = Counts.get(&Rule).copied().unwrap_or(0);

		let Name = Rule.Name();

		let Some((Allowed, Justification)) = Baseline.get(Name) else {
			Out.Error(
				"ratchet baseline",
				&format!(
					"rule {Name} is missing from {Baseline_Relative}; add an explicit justification and count"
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

			continue;
		}

		let Allowed = *Allowed;

		if Count > Allowed {
			let Samples = Samples.get(&Rule).cloned().unwrap_or_default();

			Out.Error(
				&format!("ratchet {Name} regressed"),
				&format!(
					"{Count} occurrence(s) > baseline {Allowed} (+{}); {}; samples: {}",
					Count - Allowed,
					Rule.Hint(),
					Sample(&Samples, 8)
				),
			);
		} else if Count < Allowed {
			Out.Info(
				&format!("ratchet {Name}"),
				&format!(
					"debt reduced: {Count} < baseline {Allowed}; run `Maintain Validate --Only silent-failure --UpdateBaseline` to lock it in"
				),
			);
		} else {
			Out.Pass(&format!("ratchet {Name} unchanged ({Count})"), "");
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
			Classify_Catch_Statements(&Block.statements) != Catch_Class::Other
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
	!Block.statements.is_empty()
		&& Block.statements.iter().all(|Statement| {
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
		self.Findings.push(Finding {
			Rule,

			Path:self.Relative.clone(),

			Line:Line_At(self.Text, Offset),

			Detail:Detail.to_string(),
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
		let Pushed = It.id.as_ref().map(|Id| Id.name.to_string());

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
				BindingPattern::BindingIdentifier(Id),
				Some(
					Expression::ArrowFunctionExpression(_)
					| Expression::FunctionExpression(_),
				),
			) => Some(Id.name.to_string()),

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
			let Class = Classify_Catch_Statements(&Handler.body.statements);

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
		let Catch_Member = match &It.callee {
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
		};

		if let Some(Receiver) = Catch_Member {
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
		let Class = Classify_Catch_Statements(Statements);

		if Class == Catch_Class::Other {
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
		let Messages = Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed);

		return Err(Messages.join("; "));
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

						let Is_Test_Attribute = Text == "test"
							|| (Text.starts_with("cfg(")
								&& Text.contains("test")
								&& !Text.starts_with("cfg(not("));

						if Is_Test_Attribute {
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
			let Inner:Vec<TokenTree> = Group.stream().into_iter().collect();

			Ranges.extend(Compute_Test_Ranges(&Inner));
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

	false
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
						let Previous =
							Index.checked_sub(1).and_then(|At| Tokens.get(At));

						let Is_Call = match Previous {
							Some(TokenTree::Ident(_))
							| Some(TokenTree::Group(_)) => true,

							Some(TokenTree::Punct(Punct)) => {
								matches!(Punct.as_char(), '!' | '>' | ')' | ']')
							},

							_ => false,
						};

						if Is_Call {
							return true;
						}
					},

					Delimiter::Brace | Delimiter::Bracket => {
						let Inner:Vec<TokenTree> =
							Group.stream().into_iter().collect();

						if Is_Call_Like_Tokens(&Inner) {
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
				let Text = Ident.to_string();

				if Sink_Idents.iter().any(|Sink| *Sink == Text.as_str()) {
					return true;
				}
			},

			TokenTree::Group(Group) => {
				let Inner:Vec<TokenTree> = Group.stream().into_iter().collect();

				if Tokens_Contain_Sink(&Inner) {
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

			Findings.push(Finding {
				Rule,

				Path:Relative.to_string(),

				Line,

				Detail:Detail.to_string(),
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
			let Inner:Vec<TokenTree> = Group.stream().into_iter().collect();

			Scan_Rust_List(&Inner, Relative, Lines, Test_Ranges, Findings);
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

	let Lines:Vec<&str> = Text.lines().collect();

	let mut Findings:Vec<Finding> = Vec::new();

	Scan_Rust_List(&List, Relative, &Lines, &Test_Ranges, &mut Findings);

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
		let Source = r#"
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
		"#;

		let Findings =
			Scan_TypeScript("Fixture.ts", Source).expect("OXC parses");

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
		let Source = r#"
			fn Sample(Value: Result<u8, u8>) {
				let _ = Value;
				let _ = Send(Value);
				let _ = Entry.Repository?.dispose?.();
				// swallow-policy: justified idempotent cleanup
				let _ = Close(Value);
				M!(Send(Value).await |> Best_Effort(|Error| dev_log!("{}", Error)));
				M!(Send(Value).await |> Best_Effort(|_| {}));
			}
		"#;

		let Findings = Scan_Rust("Fixture.rs", Source).expect("tokens parse");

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
}

use std::{collections::BTreeMap, path::Path};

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

use crate::Validate::{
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
