//! # Validate::Check::Execution_Spawn: raw spawn, runtime, pool and process construction live in Hosted::Execution
//!
//! ## Contract
//!
//! - First-party Rust source outside `Substrate/Hosted/Source` MUST NOT
//!   construct or drive raw execution primitives directly; it goes through the
//!   one typed owner `Hosted::Execution`.
//! - Banned AST calls (qualified paths, syn-parsed): `tokio::spawn`,
//!   `tokio::task::spawn`, `tokio::task::spawn_blocking`,
//!   `tokio::runtime::Builder::new_multi_thread`,
//!   `tokio::runtime::Builder::new_current_thread`,
//!   `tokio::runtime::Runtime::new`, `tokio::runtime::Handle::try_current`,
//!   `tauri::async_runtime::spawn`, `tauri::async_runtime::spawn_blocking`,
//!   `tauri::async_runtime::block_on`, `tauri::async_runtime::handle`,
//!   `std::thread::spawn`, `std::thread::Builder::new`, `thread::Builder::new`,
//!   `rayon::ThreadPoolBuilder::new`, `std::process::Command::new`,
//!   `tokio::process::Command::new`, `process::Command::new`.
//! - Banned runtime method calls: `.spawn(...)`, `.spawn_blocking(...)` and
//!   `.block_on(...)` whose receiver is a runtime-like value (`Handle`,
//!   `Runtime`, `RunTime`, `handle`, `runtime`, `run_time`, a field of one of
//!   those names, or a `Handle::try_current`/`Runtime::new`/builder call).
//! - `MUST` skip items and impl items carrying `#[cfg(test)]` (including
//!   `cfg(all(..., test, ...))`), test files and test directories; tests may
//!   build their own runtimes. The one Tauri registration call
//!   `tauri::async_runtime::set` is not banned: Mountain passes it
//!   `Hosted::Execution::Runtime::Tauri_Handle_Of`.
//! - The owner home `Substrate/Hosted/Source` (including `Execution/**`,
//!   `Process/**` and `Platform/Process/**`) and this validator are excluded.
//! - Scanned roots: `Element` and `Substrate` Rust sources. Generated output,
//!   documentation, build outputs, fixtures and vendored code are excluded.
//! - Removal-only baseline: `Legacy` rows are `(Path, Max_Hits,
//!   Justification)`.
//!   - A current hit in a file absent from `Legacy` is an `Error`.
//!   - A file with more current hits than its row's `Max_Hits` is an `Error`
//!     for every hit beyond the allowance.
//!   - A file with fewer hits than its row is `Info` debt reduction; a row with
//!     no current hit is `Info` to delete. Shrinking is progress; never add
//!     rows to hide new construction.
//! - `MUST` report every new hit, not stop at the first.
//! - `MUST` be registered in `Validate::Registry::All`, which makes it run in
//!   `Maintain Validate` and in `Maintain Gate` through
//!   `Gate::Derivation::Validation_HarnessCheck`.
//!
//! ## Limits
//!
//! - Path matching is exact after joining segments: a bare imported alias (`use
//!   tokio::spawn as Go; Go(...)`) or a re-exported short name is not resolved
//!   by name alone; such sites remain visible to review and the baseline scan.
//!   Macro bodies are not expressions and are not inspected.
//! - The runtime method heuristic is name-based (no type information): a
//!   non-runtime receiver named `Handle`/`Runtime` is reported, and a runtime
//!   hidden behind an unrelated variable name is not.
//! - `Legacy` allowances were seeded from a superset lexical count so every
//!   existing AST hit fits; an allowance may exceed the current AST count and
//!   then reports shrink debt rather than an error.
//! - A file that cannot be parsed is a `Warning` and is skipped, never silently
//!   treated as clean.

/// First-party roots scanned for raw execution construction.
const Roots:&[&str] = &["Element", "Substrate"];

/// Source suffix scanned.
const Extensions:&[&str] = &[".rs"];

/// Owner home and this validator are allowed to name the raw primitives.
const Owner_Prefixes:&[&str] = &[
	"Substrate/Hosted/Source/",

	"Element/Maintain/Configuration/Source/Validate/Check/Execution_Spawn.rs",
];

/// Directory names never descended into while scanning.
const Ignore_Directories:&[&str] = &[
	"Target",

	"target",

	"node_modules",

	"Generated",

	"generated",

	"Documentation",

	"Test",

	"Tests",

	"tests",

	"test",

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

	"Dependency",
];

/// Banned qualified call paths, matched exactly after joining segments.
const Path_Patterns:&[&str] = &[
	"tokio::spawn",

	"tokio::task::spawn",

	"tokio::task::spawn_blocking",

	"tokio::runtime::Builder::new_multi_thread",

	"tokio::runtime::Builder::new_current_thread",

	"tokio::runtime::Runtime::new",

	"tokio::runtime::Handle::try_current",

	"tauri::async_runtime::spawn",

	"tauri::async_runtime::spawn_blocking",

	"tauri::async_runtime::block_on",

	"tauri::async_runtime::handle",

	"std::thread::spawn",

	"std::thread::Builder::new",

	"thread::Builder::new",

	"rayon::ThreadPoolBuilder::new",

	"std::process::Command::new",

	"tokio::process::Command::new",

	"process::Command::new",
];

/// Existing raw construction files that are not migrated yet, each with the
/// maximum allowed hit count and the explicit reason it remains. Removal-only:
/// shrink or delete rows as files migrate; never add a row for a new site.
const Legacy:&[(&str, usize, &str)] = &[];

/// Report new raw execution construction and ratchet legacy ones.
pub fn Run(Options:&Options::ValidateModelOptionsRow) -> Report::Report {

	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("execution-spawn");

	let mut New_Hits:Vec<String> = Vec::new();

	let mut Shrink_Notes:Vec<String> = Vec::new();

	let mut Matched:BBTreeSet<String> = BBTreeSet::new();

	let mut Legacy_Hits:usize = 0;

	let mut Scanned_Files:usize = 0;

	let mut Unparsable:usize = 0;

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

			if Owner_Prefixes.iter().any(|Each| Relative.starts_with(*Each)) {
				continue;
			}

			Candidates.push((Relative, File));
		}
	}

	// Reading, parsing and collecting each candidate is independent per file;
	// run the scan concurrently on the shared Maintain pool and fold the
	// outcomes in walk order below so warnings, hits and baseline notes keep
	// the exact order a sequential pass produced.
	let Outcomes:Vec<Scanned> =
		::Runtime::Pool::Ordered::Fn::Fn(&Candidates, |(_, File)| {
			Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(Scan_File(File))
		})
		.unwrap_or_else(|_| {
			Candidates.iter().map(|(_, File)| Scan_File(File)).collect()
		});

	for ((Relative, _), Outcome) in Candidates.into_iter().zip(Outcomes) {
		match Outcome {
			Scanned::Read_Failed => continue,

			Scanned::Unparsable(Error) => {
				Scanned_Files += 1;

				Unparsable += 1;

				Out.Warn(
					"execution-spawn-parse",

					&format!(
						"{Relative}: cannot parse Rust source ({Error}); skipped"
					),
				);

				continue;
			},

			Scanned::Parsed(Hits) => {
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
									"{Relative}:{Line}: raw `{Token}` beyond the legacy allowance of {Max}; route it through Hosted::Execution"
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
								"{Relative}:{Line}: raw `{Token}`; use Hosted::Execution::Spawn/Runtime/Rayon or add a justified Legacy row only for a non-migratable site"
							));
						}
					},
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
			"no-raw-execution-construction",

			&format!(
				"{Scanned_Files} production Rust file(s) scanned; 0 new raw spawn/runtime/pool/process construction sites ({Legacy_Hits} legacy ratcheted in {} baseline file(s); {Unparsable} unparsable warned)",

				Legacy.len()
			),
		);
	} else {
		for Hit in &New_Hits {
			Out.Error("no-raw-execution-construction", Hit);
		}
	}

	if Legacy_Hits > 0 {
		Out.Info(
			"legacy-execution-construction",

			&format!(
				"{Legacy_Hits} raw spawn/runtime/pool/process construction hit(s) remain in {} baseline file(s); migrate to Hosted::Execution and shrink the Legacy row",

				Matched.len()
			),
		);
	}

	if !Shrink_Notes.is_empty() {
		Out.Info(
			"shrink-execution-baseline",

			&format!(
				"{} baseline row(s) can shrink or be deleted: {}",

				Shrink_Notes.len(),

				Shrink_Notes.join("; ")
			),
		);
	}

	Out
}

/// One file's independent read/parse/collect outcome.
enum Scanned {

	Read_Failed,

	Unparsable(String),

	Parsed(Vec<(usize, String)>),
}

/// Read, parse and collect one candidate file.
fn Scan_File(File:&std::path::Path) -> Scanned {

	match std::fs::read_to_string(File) {
		Err(_) => Scanned::Read_Failed,

		Ok(Text) => {
			match syn::parse_file(&Text) {
				Err(Error) => Scanned::Unparsable(format!("{Error}")),

				Ok(File_Ast) => Scanned::Parsed(Collect(&File_Ast)),
			}
		},
	}
}

/// Collect every raw construction hit as `(1-based line, token)`.
fn Collect(File:&syn::File) -> Vec<(usize, String)> {

	struct Visitor {
		Hits:Vec<(usize, String)>,
	}

	impl<'ast> syn::visit::Visit<'ast> for Visitor {
		fn visit_item(&mut self, Item:&'ast syn::Item) {
			if Item_Attrs(Item).iter().any(Is_Cfg_Test) {
				return;
			}

			syn::visit::visit_item(self, Item);
		}

		fn visit_impl_item(&mut self, Item:&'ast syn::ImplItem) {
			if Impl_Item_Attrs(Item).iter().any(Is_Cfg_Test) {
				return;
			}

			syn::visit::visit_impl_item(self, Item);
		}

		fn visit_expr_call(&mut self, Node:&'ast syn::ExprCall) {
			if let syn::Expr::Path(Function) = &*Node.func {
				let Joined = Function
					.path
					.segments
					.iter()
					.map(|Segment| Segment.ident.to_string())
					.collect::<Vec<_>>()
					.join("::");

				if Path_Patterns.iter().any(|Each| *Each == Joined) {
					self.Hits.push((
						Function.path.span().start().line,

						format!("call `{Joined}`"),
					));
				}
			}

			syn::visit::visit_expr_call(self, Node);
		}

		fn visit_expr_method_call(&mut self, Node:&'ast syn::ExprMethodCall) {
			let Method = Node.method.to_string();

			if matches!(
				Method.as_str(),

				"spawn" | "spawn_blocking" | "block_on"
			) && Looks_Like_Runtime(&Node.receiver)

			{
				self.Hits.push((
					Node.method.span().start().line,

					format!("runtime method `.{Method}`"),
				));
			}

			syn::visit::visit_expr_method_call(self, Node);
		}
	}

	let mut Visitor = Visitor { Hits:Vec::new() };

	syn::visit::Visit::visit_file(&mut Visitor, File);

	let mut Hits = Visitor.Hits;

	Hits.sort_by_key(|(Line, _)| *Line);

	Hits
}

/// Whether `Name` looks like a runtime or handle binding.
fn Runtime_Name(Name:&str) -> bool {

	Name.contains("Handle")

		|| Name.contains("Runtime")

		|| Name.contains("RunTime")

		|| matches!(Name, "handle" | "runtime" | "run_time")
}

/// Whether an expression names a runtime-like receiver.
fn Looks_Like_Runtime(Expression:&syn::Expr) -> bool {

	match Expression {
		syn::Expr::Path(Path) => {
			Path.path
				.segments
				.last()
				.is_some_and(|Segment| Runtime_Name(&Segment.ident.to_string()))
		},

		syn::Expr::Field(Field) => {
			(match &Field.member {
				syn::Member::Named(Ident) => Runtime_Name(&Ident.to_string()),

				syn::Member::Unnamed(_) => false,
			}) || Looks_Like_Runtime(&Field.base)
		},

		syn::Expr::Call(Call) => {
			match &*Call.func {
				syn::Expr::Path(Path) => {
					Path.path.segments.last().is_some_and(|Segment| {
						matches!(
							Segment.ident.to_string().as_str(),

							"try_current"
								| "new_multi_thread"
								| "new_current_thread"
								| "new"
						)
					})
				},

				_ => false,
			}
		},

		syn::Expr::MethodCall(Call) => {
			matches!(
				Call.method.to_string().as_str(),

				"unwrap" | "expect" | "handle" | "try_current"
			) && Looks_Like_Runtime(&Call.receiver)
		},

		syn::Expr::Try(Attempt) => Looks_Like_Runtime(&Attempt.expr),

		syn::Expr::Reference(Reference) => Looks_Like_Runtime(&Reference.expr),

		syn::Expr::Paren(Paren) => Looks_Like_Runtime(&Paren.expr),

		_ => false,
	}
}

/// Attributes of one item.
fn Item_Attrs(Item:&syn::Item) -> &[syn::Attribute] {

	match Item {
		syn::Item::Const(Each) => &Each.attrs,

		syn::Item::Enum(Each) => &Each.attrs,

		syn::Item::ExternCrate(Each) => &Each.attrs,

		syn::Item::Fn(Each) => &Each.attrs,

		syn::Item::ForeignMod(Each) => &Each.attrs,

		syn::Item::Impl(Each) => &Each.attrs,

		syn::Item::Macro(Each) => &Each.attrs,

		syn::Item::Mod(Each) => &Each.attrs,

		syn::Item::Static(Each) => &Each.attrs,

		syn::Item::Struct(Each) => &Each.attrs,

		syn::Item::Trait(Each) => &Each.attrs,

		syn::Item::TraitAlias(Each) => &Each.attrs,

		syn::Item::Type(Each) => &Each.attrs,

		syn::Item::Union(Each) => &Each.attrs,

		syn::Item::Use(Each) => &Each.attrs,

		_ => &[],
	}
}

/// Attributes of one impl item.
fn Impl_Item_Attrs(Item:&syn::ImplItem) -> &[syn::Attribute] {

	match Item {
		syn::ImplItem::Const(Each) => &Each.attrs,

		syn::ImplItem::Fn(Each) => &Each.attrs,

		syn::ImplItem::Type(Each) => &Each.attrs,

		syn::ImplItem::Macro(Each) => &Each.attrs,

		_ => &[],
	}
}

/// Whether an attribute is `#[cfg(test)]` (or an `all(...)` that requires it).
fn Is_Cfg_Test(Attr:&syn::Attribute) -> bool {

	let Tokens = Attr.meta.to_token_stream().to_string().replace(' ', "");

	Tokens == "cfg(test)"
		|| (Tokens.starts_with("cfg(all(") && Tokens.contains("test"))
}

/// Whether a file name is a test module or test file (excluded by policy).
fn Ignored_File(Name:&str) -> bool {

	matches!(
		Name.rsplit_once('.').map(|(Before, _)| Before).unwrap_or(Name),

		"Test" | "Tests" | "tests"
	) || Name.contains(".test.")

		|| Name.contains(".spec.")
}

#[cfg(test)]
mod Test {
	use super::Run;

	use ::ValidateModel::{Options, Report};

	fn Scratch(Name:&str) -> std::path::PathBuf {
		let Root = std::env::temp_dir()
			.join(format!("land-execution-spawn-{Name}-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(Root.join("Element/Demo/Source"))
			.expect("create source dir");

		std::fs::create_dir_all(Root.join("Substrate/Demo/Source"))
			.expect("create substrate dir");

		std::fs::write(
			Root.join("Element/Demo/Source/Clean.rs"),

			"pub fn Clean() {}\n",
		)
		.expect("write clean");

		std::fs::write(
			Root.join("Element/Demo/Source/Banned.rs"),

			"pub fn Spawn() {\n\tstd::thread::spawn(|| {});\n}\n",
		)
		.expect("write banned");

		std::fs::write(
			Root.join("Element/Demo/Source/Unparsable.rs"),

			"pub fn Broken( {\n",
		)
		.expect("write unparsable");

		std::fs::write(
			Root.join("Substrate/Demo/Source/Process.rs"),

			"pub fn Process() {\n\tlet _ = std::process::Command::new(\"x\");\n}\n",
		)
		.expect("write process");

		Root
	}

	#[test]
	fn Parallel_Scan_Matches_Sequential_Report_Order() {
		let Root = Scratch("parallel");

		let Options = Options::ValidateModelOptionsRow {
			Root:Some(Root.clone()),

			..Options::ValidateModelOptionsRow::default()
		};

		let Sequential = Run(&Options);

		let Again = Run(&Options);

		assert_eq!(
			Sequential, Again,

			"repeated scans produce the same ordered report"
		);

		let Errors:Vec<&str> = Sequential
			.Results
			.iter()
			.filter(|Each| Each.Level == Report::Level::Error)
			.map(|Each| Each.Detail.as_str())
			.collect();

		assert_eq!(Errors.len(), 2, "two new raw construction hits");

		assert!(
			Errors[0].contains("Element/Demo/Source/Banned.rs"),

			"first error is Banned: {Errors:?}"
		);

		assert!(
			Errors[1].contains("Substrate/Demo/Source/Process.rs"),

			"second error is Process: {Errors:?}"
		);

		let Warnings:Vec<&str> = Sequential
			.Results
			.iter()
			.filter(|Each| Each.Level == Report::Level::Warning)
			.map(|Each| Each.Detail.as_str())
			.collect();

		assert_eq!(Warnings.len(), 1, "one parse warning");

		assert!(
			Warnings[0].contains("Unparsable.rs"),

			"warning names the unparsable file: {Warnings:?}"
		);

		let Concurrent:Vec<Report::Report> = std::thread::scope(|Scope| {
			let Handles:Vec<_> = (0..4)
				.map(|_| Scope.spawn(|| Run(&Options)))
				.collect();

			Handles
				.into_iter()
				.map(|Handle| Handle.join().expect("scan worker"))
				.collect()
		});

		for Each in Concurrent {
			assert_eq!(
				Each, Sequential,

				"concurrent scan report equals the sequential pass"
			);
		}

		let _ = std::fs::remove_dir_all(&Root);
	}
}

use bbtree::unsync::BBTreeSet;

use syn::spanned::Spanned as _;

use quote::ToTokens;

use ::ValidateModel::{
	Options,
	Report,
	Repository::{Relative_To, Walk, Walk_Options},
};
