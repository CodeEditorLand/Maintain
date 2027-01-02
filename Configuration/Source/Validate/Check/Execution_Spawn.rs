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
//! - Imported aliases are resolved from `use` declarations in file, module and
//!   block scope, so `use std::process::Command; Command::new(...)`,
//!   `use std::process::Command as X; X::new(...)`, grouped
//!   `use std::{path::Path, process::Command}; Command::new(...)` and glob
//!   `use std::process::*; Command::new(...)` are reported as the banned path.
//!   A banned path is reported as any expression path, not only as the callee
//!   of a call: `let New = std::process::Command::new;`.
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
//! - Path matching is syntactic and lexical: a path matches after joining
//!   segments, or after resolving its leading name through the enclosing `use`
//!   declarations (and glob prefixes). A name with no matching import, a
//!   re-export from another module, a type alias, or a path hidden in a macro
//!   body is not resolved; such sites remain visible to review and the baseline
//!   scan. Macro bodies are not expressions and are not inspected.
//! - The runtime method heuristic is name-based (no type information): a
//!   non-runtime receiver named `Handle`/`Runtime` is reported, and a runtime
//!   hidden behind an unrelated variable name is not.
//! - `Legacy` allowances were seeded from a superset lexical count so every
//!   existing AST hit fits; an allowance may exceed the current AST count and
//!   then reports shrink debt rather than an error.
//! - A file that cannot be parsed is a `Warning` and is skipped, never silently
//!   treated as clean.

/// First-party roots scanned for raw execution construction.
const Roots: &[&str] = &["Element", "Substrate"];

/// Source suffix scanned.
const Extensions: &[&str] = &[".rs"];

/// Owner home and this validator are allowed to name the raw primitives.
const Owner_Prefixes: &[&str] = &[
	"Substrate/Hosted/Source/",
	"Element/Maintain/Configuration/Source/Validate/Check/Execution_Spawn.rs",
];

/// Directory names never descended into while scanning.
const Ignore_Directories: &[&str] = &[
	"Target",
	"target",
	"node_modules",
	"Generated",
	"generated",
	"Documentation",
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
const Path_Patterns: &[&str] = &[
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
const Legacy: &[(&str, usize, &str)] = &[];

/// Report new raw execution construction and ratchet legacy ones.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("execution-spawn");

	let mut New_Hits: Vec<String> = Vec::new();

	let mut Shrink_Notes: Vec<String> = Vec::new();

	let mut Matched: BBTreeSet<String> = BBTreeSet::new();

	let mut Legacy_Hits: usize = 0;

	let mut Scanned_Files: usize = 0;

	let mut Unparsable: usize = 0;

	let mut Candidates: Vec<(String, std::path::PathBuf)> = Vec::new();

	for Base in Roots {
		let Walk_Options = Walk_Options {
			Extensions: Some(Extensions),

			Ignore_Directories,

			Ignore_File: Some({
				let Eliminated: &dyn Fn(&str) -> bool = &Ignored_File;

				Eliminated
			}),

			Max_Bytes: None,
		};

		for File in Walk(&Root.join(Base), &Walk_Options) {
			let Relative = Relative_To(&Root, &File);

			if ::Boundary::Test_Path::Fn(&Relative) {
				continue;
			}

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
	let Outcomes: Vec<Scanned> =
		::Runtime::Pool::Ordered::Fn::Fn(&Candidates, |(_, File)| {
			Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(Scan_File(
				File,
			))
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

				match Legacy
					.iter()
					.find(|(Path, ..)| *Path == Relative.as_str())
				{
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
fn Scan_File(File: &std::path::Path) -> Scanned {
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

/// Imported names and glob prefixes visible in one lexical scope.
#[derive(Default)]
struct Imports {
	Names: Vec<(String, String)>,

	Globs: Vec<String>,
}

/// The imports declared directly in one module body.
fn Module_Imports(Items: &[syn::Item]) -> Imports {
	let mut Scope = Imports::default();

	for Item in Items {
		if let syn::Item::Use(Use) = Item {
			if !Use.attrs.iter().any(Is_Cfg_Test) {
				Collect_Use_Tree(&[], &Use.tree, &mut Scope);
			}
		}
	}

	Scope
}

/// The imports declared directly in one block body.
fn Block_Imports(Statements: &[syn::Stmt]) -> Imports {
	let mut Scope = Imports::default();

	for Statement in Statements {
		if let syn::Stmt::Item(syn::Item::Use(Use)) = Statement {
			if !Use.attrs.iter().any(Is_Cfg_Test) {
				Collect_Use_Tree(&[], &Use.tree, &mut Scope);
			}
		}
	}

	Scope
}

/// Collect the local names and glob prefixes of one `use` tree.
fn Collect_Use_Tree(Prefix: &[String], Tree: &syn::UseTree, Out: &mut Imports) {
	match Tree {
		syn::UseTree::Path(Path) => {
			let mut Next = Prefix.to_vec();

			Next.push(Path.ident.to_string());

			Collect_Use_Tree(&Next, &Path.tree, Out);
		},

		syn::UseTree::Name(Name) => {
			let Ident = Name.ident.to_string();

			if Ident == "self" {
				if let Some((Last, Parent)) = Prefix.split_last() {
					Out.Names.push((Last.clone(), Parent.join("::")));
				}
			} else {
				let mut Full = Prefix.to_vec();

				Full.push(Ident.clone());

				Out.Names.push((Ident, Full.join("::")));
			}
		},

		syn::UseTree::Rename(Rename) => {
			let Ident = Rename.ident.to_string();

			let Local = Rename.rename.to_string();

			if Ident != "self" && Local != "_" {
				let mut Full = Prefix.to_vec();

				Full.push(Ident);

				Out.Names.push((Local, Full.join("::")));
			}
		},

		syn::UseTree::Group(Group) => {
			for Item in &Group.items {
				Collect_Use_Tree(Prefix, Item, Out);
			}
		},

		syn::UseTree::Glob(_) => {
			if !Prefix.is_empty() {
				Out.Globs.push(Prefix.join("::"));
			}
		},
	}
}

/// Collect every raw construction hit as `(1-based line, token)`.
fn Collect(File: &syn::File) -> Vec<(usize, String)> {
	struct Visitor {
		Hits: Vec<(usize, String)>,

		Scopes: Vec<Imports>,
	}

	impl Visitor {
		/// Resolve one expression path through the enclosing import scopes and
		/// return the banned path it names, when it names one.
		fn Resolve(&self, Joined: &str) -> Option<String> {
			if Path_Patterns.iter().any(|Each| *Each == Joined) {
				return Some(Joined.to_string());
			}

			let First = Joined.split("::").next().unwrap_or(Joined);

			let Rest = &Joined[First.len()..];

			for Scope in self.Scopes.iter().rev() {
				if let Some((_, Target)) = Scope
					.Names
					.iter()
					.rev()
					.find(|(Local, _)| Local.as_str() == First)
				{
					return Some(format!("{Target}{Rest}"));
				}

				for Glob in &Scope.Globs {
					let Candidate = format!("{Glob}::{Joined}");

					if Path_Patterns.iter().any(|Each| *Each == Candidate.as_str()) {
						return Some(Candidate);
					}
				}
			}

			None
		}

		/// Record a banned expression path with its imported spelling.
		fn Check_Path(&mut self, Function: &syn::ExprPath, Kind: &str) {
			if Function.qself.is_some() {
				return;
			}

			let Joined = Function
				.path
				.segments
				.iter()
				.map(|Segment| Segment.ident.to_string())
				.collect::<Vec<_>>()
				.join("::");

			if let Some(Resolved) = self.Resolve(&Joined) {
				let Token = match Resolved.as_str() == Joined {
					true => format!("{Kind} `{Resolved}`"),

					false => {
						format!("{Kind} `{Resolved}` via `{Joined}`")
					},
				};

				self.Hits.push((Function.path.span().start().line, Token));
			}
		}
	}

	impl<'ast> syn::visit::Visit<'ast> for Visitor {
		fn visit_item(&mut self, Item: &'ast syn::Item) {
			if Item_Attrs(Item).iter().any(Is_Cfg_Test) {
				return;
			}

			syn::visit::visit_item(self, Item);
		}

		fn visit_impl_item(&mut self, Item: &'ast syn::ImplItem) {
			if Impl_Item_Attrs(Item).iter().any(Is_Cfg_Test) {
				return;
			}

			syn::visit::visit_impl_item(self, Item);
		}

		fn visit_item_mod(&mut self, Node: &'ast syn::ItemMod) {
			match &Node.content {
				Some((_, Items)) => {
					self.Scopes.push(Module_Imports(Items));

					syn::visit::visit_item_mod(self, Node);

					self.Scopes.pop();
				},

				None => {
					syn::visit::visit_item_mod(self, Node);
				},
			}
		}

		fn visit_block(&mut self, Node: &'ast syn::Block) {
			self.Scopes.push(Block_Imports(&Node.stmts));

			syn::visit::visit_block(self, Node);

			self.Scopes.pop();
		}

		fn visit_expr_call(&mut self, Node: &'ast syn::ExprCall) {
			if let syn::Expr::Path(Function) = &*Node.func {
				self.Check_Path(Function, "call");

				for Argument in &Node.args {
					syn::visit::visit_expr(self, Argument);
				}

				syn::visit::visit_path(self, &Function.path);

				return;
			}

			syn::visit::visit_expr_call(self, Node);
		}

		fn visit_expr_path(&mut self, Node: &'ast syn::ExprPath) {
			self.Check_Path(Node, "path");

			syn::visit::visit_expr_path(self, Node);
		}

		fn visit_expr_method_call(&mut self, Node: &'ast syn::ExprMethodCall) {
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

	let mut Visitor = Visitor {
		Hits: Vec::new(),

		Scopes: vec![Module_Imports(&File.items)],
	};

	syn::visit::Visit::visit_file(&mut Visitor, File);

	let mut Hits = Visitor.Hits;

	Hits.sort_by_key(|(Line, _)| *Line);

	Hits
}

/// Whether `Name` looks like a runtime or handle binding.
fn Runtime_Name(Name: &str) -> bool {
	Name.contains("Handle")
		|| Name.contains("Runtime")
		|| Name.contains("RunTime")
		|| matches!(Name, "handle" | "runtime" | "run_time")
}

/// Whether an expression names a runtime-like receiver.
fn Looks_Like_Runtime(Expression: &syn::Expr) -> bool {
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
fn Item_Attrs(Item: &syn::Item) -> &[syn::Attribute] {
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
fn Impl_Item_Attrs(Item: &syn::ImplItem) -> &[syn::Attribute] {
	match Item {
		syn::ImplItem::Const(Each) => &Each.attrs,

		syn::ImplItem::Fn(Each) => &Each.attrs,

		syn::ImplItem::Type(Each) => &Each.attrs,

		syn::ImplItem::Macro(Each) => &Each.attrs,

		_ => &[],
	}
}

/// Whether an attribute is `#[cfg(test)]` (or an `all(...)` that requires it).
fn Is_Cfg_Test(Attr: &syn::Attribute) -> bool {
	let Tokens = Attr.meta.to_token_stream().to_string().replace(' ', "");

	Tokens == "cfg(test)"
		|| (Tokens.starts_with("cfg(all(") && Tokens.contains("test"))
}

/// Whether a file name is a test module or test file (excluded by policy).
fn Ignored_File(Name: &str) -> bool {
	::Boundary::Test_Path::File_Name(Name)
}

#[cfg(test)]
mod Test {
	use ::ValidateModel::{Options, Report};

	use super::Run;

	fn Scratch(Name: &str) -> std::path::PathBuf {
		let Root = std::env::temp_dir().join(format!(
			"land-execution-spawn-{Name}-{}",
			std::process::id()
		));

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
			Root: Some(Root.clone()),

			..Options::ValidateModelOptionsRow::default()
		};

		let Sequential = Run(&Options);

		let Again = Run(&Options);

		assert_eq!(
			Sequential, Again,
			"repeated scans produce the same ordered report"
		);

		let Errors: Vec<&str> = Sequential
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

		let Warnings: Vec<&str> = Sequential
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

		let Concurrent: Vec<Report::Report> = std::thread::scope(|Scope| {
			let Handles: Vec<_> =
				(0..4).map(|_| Scope.spawn(|| Run(&Options))).collect();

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

	/// Create a scratch root with imported-alias bypasses, expression-position
	/// paths, local `Command` lookalikes, test-only imports, and the excluded
	/// Hosted owner home.
	fn Alias_Scratch(Name: &str) -> std::path::PathBuf {
		let Root = std::env::temp_dir().join(format!(
			"land-execution-spawn-alias-{Name}-{}",
			std::process::id()
		));

		let _ = std::fs::remove_dir_all(&Root);

		for Directory in ["Element/Demo/Source", "Substrate/Hosted/Source/Process"] {
			std::fs::create_dir_all(Root.join(Directory))
				.expect("create alias source dir");
		}

		let Files: &[(&str, &str)] = &[
			(
				"Element/Demo/Source/Imported.rs",
				r#"pub fn Imported() {
	let _ = Command::new("x");
}

use std::process::Command;
"#,
			),
			(
				"Element/Demo/Source/Renamed.rs",
				r#"use std::process::Command as Runner;

pub fn Renamed() {
	let _ = Runner::new("x");
}
"#,
			),
			(
				"Element/Demo/Source/Grouped.rs",
				r#"use std::{path::PathBuf, process::Command};

pub fn Grouped() {
	let _ = Command::new("x");
	let _ = PathBuf::new();
}
"#,
			),
			(
				"Element/Demo/Source/BlockScoped.rs",
				r#"pub fn BlockScoped() {
	#[cfg(unix)]
	{
		use std::process::Command;

		let _ = Command::new("ps");
	}
}
"#,
			),
			(
				"Element/Demo/Source/Globbed.rs",
				r#"use std::process::*;

pub fn Globbed() {
	let _ = Command::new("x");
}
"#,
			),
			(
				"Element/Demo/Source/Expression.rs",
				r#"pub fn Expression() {
	let _ = std::process::Command::new;
}
"#,
			),
			(
				"Element/Demo/Source/Local.rs",
				r#"struct Command;

impl Command {
	fn New() -> Self {
		Command
	}
}

pub fn Local() {
	let _ = Command::New();
}
"#,
			),
			(
				"Element/Demo/Source/TestOnly.rs",
				r#"#[cfg(test)]
mod Tests {
	use std::process::Command;

	pub fn Test() {
		let _ = Command::new("x");
	}
}
"#,
			),
			(
				"Substrate/Hosted/Source/Process/Allowed.rs",
				r#"use std::process::Command;

pub fn Allowed() {
	let _ = Command::new("x");
	let _ = std::process::Command::new("y");
}
"#,
			),
		];

		for (Path, Source) in Files {
			std::fs::write(Root.join(Path), Source).expect("write alias source");
		}

		Root
	}

	#[test]
	fn Imported_Command_Aliases_And_Expression_Paths_Are_Flagged() {
		let Root = Alias_Scratch("flagged");

		let Options = Options::ValidateModelOptionsRow {
			Root: Some(Root.clone()),

			..Options::ValidateModelOptionsRow::default()
		};

		let Outcome = Run(&Options);

		let Errors: Vec<&str> = Outcome
			.Results
			.iter()
			.filter(|Each| Each.Level == Report::Level::Error)
			.map(|Each| Each.Detail.as_str())
			.collect();

		assert_eq!(
			Errors.len(),
			6,
			"six imported-alias and expression bypass hits: {Errors:?}"
		);

		let Expected: &[&str] = &[
			"Element/Demo/Source/Imported.rs:2:",
			"Element/Demo/Source/Renamed.rs:4:",
			"Element/Demo/Source/Grouped.rs:4:",
			"Element/Demo/Source/BlockScoped.rs:6:",
			"Element/Demo/Source/Globbed.rs:4:",
			"Element/Demo/Source/Expression.rs:2:",
		];

		for Location in Expected {
			assert!(
				Errors.iter().any(|Each| Each.contains(*Location)),
				"missing alias hit at {Location}: {Errors:?}"
			);
		}

		for Detail in &Errors {
			assert!(
				Detail.contains("`std::process::Command::new`"),
				"hit names the resolved banned path: {Detail}"
			);
		}

		for Excluded in ["Local.rs", "TestOnly.rs", "Allowed.rs"] {
			assert!(
				!Errors.iter().any(|Each| Each.contains(Excluded)),
				"excluded or lookalike site flagged ({Excluded}): {Errors:?}"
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
