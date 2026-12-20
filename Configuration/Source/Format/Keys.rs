//! # Format::Keys: sort the keys of object-like literals
//!
//! ## Contract
//!
//! - `Rust(Target:&Target::Struct) -> Type<Outcome::Struct>`: sort the keys of
//!   `json!({ ... })` maps in one Rust file and return the outcome.
//! - `TypeScript(Target:&Target::Struct) -> Type<Outcome::Struct>`: sort the
//!   keys of object literals in one script file and return the outcome.
//! - `Is_Script(Path:&Path) -> bool`: whether the path has a script extension
//!   (`ts`, `tsx`, `mts`, `cts`, `js`, `jsx`, `mjs`, `cjs`).
//! - `Transform_Rust(Source:&str, _Path:&Path) -> String` and
//!   `Transform_TypeScript(Source:&str, Path:&Path) -> String`: the sorted
//!   text, or the source unchanged when it does not parse.
//! - `MUST` replace only the entry spans; every separator (comma, blank line,
//!   indentation) stays in its slot (mechanism: `Rewrite_Container`).
//! - `MUST` leave a container alone with fewer than two entries, and a TS
//!   object with a spread or computed key (mechanism: `Entries.len() >= 2`,
//!   `Valid`).
//! - `MUST NOT` reorder a Rust struct literal; only `json!` brace groups are
//!   collected (mechanism: `Collector::visit_expr_macro`).
//! - Refuses a path under an `Exclude` directory and a file that is not UTF-8
//!   by reporting `Skipped` (mechanism: `Keep`, `from_utf8`).
//!
//! ## Limits
//!
//! - Sorts `json!` maps only, not struct literals or `serde_json::Map`
//!   construction.
//! - Does not normalise spacing or indentation; `rustfmt` and Prettier do that
//!   afterwards.
//! - Attaches only leading comment-only lines and a same-line trailing comment
//!   to an entry.
//!
//! Cohesive mechanism: `Rust`, `TypeScript`, `Is_Script`, `Transform_Rust` and
//! `Transform_TypeScript` share one `Sort` and `Rewrite_Range` walk over the
//! entry spans; splitting them would duplicate the sort.
//!
//! Because: a literal map is read by key, so its order is noise a reader pays
//! for on every edit.

use std::{fs, path::Path};

use crate::{
	Format::{Kind, Outcome, Target},
	Runtime::Error::Result::Type,
};

/// One `key: value` entry: its byte range in the source and its sort key.
struct Entry {

	/// The first byte of the entry.
	Start:usize,

	/// The byte after the entry.
	End:usize,

	/// The key text the entry is sorted by.
	Key:String,
}

/// One object-like container: its entries in source order.
struct Container {

	/// The container's entries, in source order.
	Entries:Vec<Entry>,
}

/// Sort the keys of `json!({ ... })` maps in one Rust file.
///
/// # Errors
///
/// Returns `Err` when the file cannot be read or written.
pub fn Rust(Target:&Target::Struct) -> Type<Outcome::Struct> {

	Apply(Target, Transform_Rust)
}

/// Sort the keys of object literals in one script file.
///
/// # Errors
///
/// Returns `Err` when the file cannot be read or written.
pub fn TypeScript(Target:&Target::Struct) -> Type<Outcome::Struct> {

	Apply(Target, Transform_TypeScript)
}

/// Whether the path is a script this pass reads.
pub fn Is_Script(Path:&Path) -> bool {

	match Path.extension().and_then(|Each| Each.to_str()) {
		Some("ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs") => {
			true
		},

		_ => false,
	}
}

/// Read, transform, and write back when the text changed.
fn Apply(
	Target:&Target::Struct,

	Transform:fn(&str, &Path) -> String,
) -> Type<Outcome::Struct> {

	match Keep(&Target.Path) {
		true => {},

		false => return Ok(Skipped(Target)),
	}

	let Bytes = fs::read(&Target.Path)?;

	let Text = match std::str::from_utf8(&Bytes) {
		Ok(Each) => Each,

		Err(_) => return Ok(Skipped(Target)),
	};

	let Done = Transform(Text, &Target.Path);

	match Done == Text {
		true => Ok(Unchanged(Target)),

		false => {
			fs::write(&Target.Path, Done.as_bytes())?;

			Ok(Changed(Target))
		},
	}
}

/// Sort the keys of one Rust source.
pub fn Transform_Rust(Source:&str, _Path:&Path) -> String {

	let Parsed = match syn::parse_file(Source) {
		Ok(Each) => Each,

		Err(_) => return Source.to_string(),
	};

	let mut Collector = Collector { Containers:Vec::new(), Source };

	syn::visit::Visit::visit_file(&mut Collector, &Parsed);

	let Comments = Rust_Comments(Source);

	Sort(Source, &Comments, Collector.Containers)
}

/// Sort the keys of one script source.
pub fn Transform_TypeScript(Source:&str, Path:&Path) -> String {

	let Language = match Language(Path) {
		Some(Each) => Each,

		None => return Source.to_string(),
	};

	let Allocator = oxc_allocator::Allocator::default();

	let Parsed = oxc_parser::Parser::new(&Allocator, Source, Language).parse();

	match Parsed.diagnostics.is_empty() {
		true => {},

		false => return Source.to_string(),
	}

	let mut Collector = Script_Collector { Source, Containers:Vec::new() };

	oxc_ast_visit::Visit::visit_program(&mut Collector, &Parsed.program);

	let Comments:Vec<(usize, usize)> = Parsed
		.program
		.comments
		.iter()
		.map(|Each| (Each.span.start as usize, Each.span.end as usize))
		.collect();

	Sort(Source, &Comments, Collector.Containers)
}

/// The Rust AST walk: `json!` brace groups and struct literals.
struct Collector<'a> {

	Source:&'a str,

	Containers:Vec<Container>,
}

impl<'a, 'ast> syn::visit::Visit<'ast> for Collector<'a> {

	fn visit_expr_macro(&mut self, Node:&'ast syn::ExprMacro) {
		let Name = Node
			.mac
			.path
			.segments
			.last()
			.map(|Each| Each.ident.to_string())
			.unwrap_or_default();

		match Name.as_str() {
			"json" => self.Scan_Tokens(&Node.mac.tokens),

			_ => {},
		}

		syn::visit::visit_expr_macro(self, Node);
	}
}

impl<'a> Collector<'a> {

	/// Walk a token stream for brace groups that hold `key: value` entries.
	fn Scan_Tokens(&mut self, Tokens:&proc_macro2::TokenStream) {
		use proc_macro2::{Delimiter, TokenTree};

		for Tree in Tokens.clone() {
			match Tree {
				TokenTree::Group(Group) => {
					match Group.delimiter() {
						Delimiter::Brace => self.Scan_Object(&Group.stream()),

						_ => {},
					}

					self.Scan_Tokens(&Group.stream());
				},

				_ => {},
			}
		}
	}

	/// Split one brace group's tokens into `key: value` entries.
	fn Scan_Object(&mut self, Tokens:&proc_macro2::TokenStream) {
		use proc_macro2::{TokenStream, TokenTree};

		let mut Groups:Vec<Vec<TokenTree>> = vec![Vec::new()];

		for Tree in Tokens.clone() {
			match Tree {
				TokenTree::Punct(Each) if Each.as_char() == ',' => {
					Groups.push(Vec::new());
				},

				Other => {
					match Groups.last_mut() {
						Some(Each) => Each.push(Other),

						None => {},
					}
				},
			}
		}

		let mut Entries:Vec<Entry> = Vec::new();

		for Each in Groups {
			match Each.is_empty() {
				true => continue,

				false => {},
			}

			let Key = match Each.first() {
				Some(TokenTree::Ident(Ident)) => Ident.to_string(),

				Some(TokenTree::Literal(Literal)) => {
					match Literal_Key(&Literal.to_string()) {
						Some(Key) => Key,

						None => return,
					}
				},

				_ => return,
			};

			match Each.get(1) {
				Some(TokenTree::Punct(Punct)) if Punct.as_char() == ':' => {},

				_ => return,
			}

			let First = match Each.first() {
				Some(TokenTree::Ident(Ident)) => Ident.span(),

				Some(TokenTree::Literal(Literal)) => Literal.span(),

				_ => return,
			};

			let Last = match Each.last() {
				Some(Tree) => Tree.span(),

				None => return,
			};

			let Joined = match First.join(Last) {
				Some(Each) => Each,

				None => return,
			};

			match Eliminate::Transform::Span::Fn(Joined, self.Source) {
				Some((Start, End)) => Entries.push(Entry { End, Key, Start }),

				None => return,
			}
		}

		match Entries.len() >= 2 {
			true => self.Containers.push(Container { Entries }),

			false => {},
		}
	}
}

/// The key text of a string literal token, without its quotes.
fn Literal_Key(Text:&str) -> Option<String> {

	let Trimmed = Text.trim_start_matches(['r', '#']);

	let Inner = Trimmed.strip_prefix('"')?.strip_suffix('"')?;

	Some(Inner.to_string())
}

/// The script AST walk: object literals whose properties are all static.
struct Script_Collector<'a> {

	Source:&'a str,

	Containers:Vec<Container>,
}

impl<'a> oxc_ast_visit::Visit<'a> for Script_Collector<'a> {

	/// Collect one object literal whose properties are all static keys, then
	/// walk its children.
	fn visit_object_expression(
		&mut self,

		Node:&oxc_ast::ast::ObjectExpression<'a>,
	) {
		if Node.properties.len() >= 2 {
			let mut Entries:Vec<Entry> = Vec::new();

			let mut Valid = true;

			for Each in &Node.properties {
				let Property = match Each {
					oxc_ast::ast::ObjectPropertyKind::ObjectProperty(Each) => {
						Each
					},

					_ => {
						Valid = false;

						break;
					},
				};

				let Key = match &Property.key {
					oxc_ast::ast::PropertyKey::StaticIdentifier(Ident) => {
						Ident.name.to_string()
					},

					oxc_ast::ast::PropertyKey::StaticStringLiteral(Text) => {
						Text.value.as_str().unwrap_or("").to_string()
					},

					oxc_ast::ast::PropertyKey::StaticNumericLiteral(Number) => {
						Number.value.to_string()
					},

					_ => {
						Valid = false;

						break;
					},
				};

				Entries.push(Entry {
					End:Property.span.end as usize,

					Key,

					Start:Property.span.start as usize,
				});
			}

			match Valid && Entries.len() >= 2 {
				true => self.Containers.push(Container { Entries }),

				false => {},
			}
		}

		oxc_ast_visit::walk::walk_object_expression(self, Node);
	}
}

/// The comment ranges of one Rust source, from the rust-analyzer `syntax`
/// crate's lossless tree.
fn Rust_Comments(Source:&str) -> Vec<(usize, usize)> {

	let Parsed =
		syntax::SourceFile::parse(Source, syntax::Edition::Edition2024);

	let Tree = Parsed.syntax_node();

	let mut Out:Vec<(usize, usize)> = Vec::new();

	for Each in Tree.descendants_with_tokens() {
		match Each.into_token() {
			Some(Token) => {
				match Token.kind() {
					syntax::SyntaxKind::COMMENT => {
						let Range = Token.text_range();

						Out.push((
							u32::from(Range.start()) as usize,

							u32::from(Range.end()) as usize,
						));
					},

					_ => {},
				}
			},

			None => {},
		}
	}

	Out
}

/// Extend each entry over the comments the parser attached to it: the
/// comment-only lines directly above it (leading) and a same-line comment
/// after it (trailing), so comments travel with the key they document.
fn Attach_Comments(
	Source:&str,

	Comments:&[(usize, usize)],

	Entries:&mut [Entry],
) {

	let Count = Entries.len();

	for Index in 0..Count {
		let Floor = match Index {
			0 => 0,

			_ => Entries[Index - 1].End,
		};

		let mut Start = Entries[Index].Start;

		loop {
			let mut Found:Option<usize> = None;

			for (Begin, End) in Comments {
				match *End > Start || *Begin < Floor {
					true => continue,

					false => {},
				}

				let Gap = Source.get(*End..Start).unwrap_or("");

				let Clean = Gap.chars().all(|Each| Each.is_whitespace())

					&& Gap.matches('\n').count() <= 1;

				match Clean && Own_Line(Source, *Begin) {
					true => Found = Some(*Begin),

					false => {},
				}
			}

			match Found {
				Some(New) => Start = New,

				None => break,
			}
		}

		Entries[Index].Start = Start;

		let End = Entries[Index].End;

		for (Begin, Finish) in Comments {
			match *Begin < End {
				true => continue,

				false => {},
			}

			let Gap = Source.get(End..*Begin).unwrap_or("");

			let Clean = Gap
				.chars()
				.all(|Each| Each == ',' || Each == ' ' || Each == '\t');

			match Clean {
				true => {
					Entries[Index].End = *Finish;

					break;
				},

				false => {},
			}
		}
	}
}

/// Whether only whitespace precedes a comment on its line.
fn Own_Line(Source:&str, At:usize) -> bool {

	let Head = Source.get(..At).unwrap_or("");

	match Head.rfind('\n') {
		Some(Index) => Head[Index + 1..].trim().is_empty(),

		None => Head.trim().is_empty(),
	}
}

/// Sort every collected container, nested ones included.
fn Sort(
	Source:&str,

	Comments:&[(usize, usize)],

	mut Containers:Vec<Container>,
) -> String {

	for Each in &mut Containers {
		Attach_Comments(Source, Comments, &mut Each.Entries);
	}

	Containers.retain(|Each| Each.Entries.len() >= 2);

	Containers.sort_by_key(|Each| Each.Entries[0].Start);

	match Containers.is_empty() {
		true => Source.to_string(),

		false => Rewrite_Range(Source, 0, Source.len(), &Containers),
	}
}

/// Rewrite one range of the source, handling containers at this level.
fn Rewrite_Range(
	Source:&str,

	Start:usize,

	End:usize,

	All:&[Container],
) -> String {

	let Range = Source.get(Start..End).unwrap_or("");

	let mut Cursor = Start;

	let mut Edits:Vec<(usize, usize, String)> = Vec::new();

	for Each in All {
		let First = Each.Entries[0].Start;

		let Last = Each.Entries[Each.Entries.len() - 1].End;

		match First < Start || Last > End || First < Cursor {
			true => continue,

			false => {},
		}

		Edits.push((
			First - Start,

			Last - Start,

			Rewrite_Container(Source, Each, All),
		));

		Cursor = Last;
	}

	Hosted::Text::Splice(Range, &Edits).unwrap_or_else(|_| Range.to_string())
}

/// Rewrite one container: recursively rewrite each entry, then reorder the
/// entry texts among the existing slots.
fn Rewrite_Container(
	Source:&str,

	Container:&Container,

	All:&[Container],
) -> String {

	let Count = Container.Entries.len();

	let mut Texts:Vec<(String, String)> = Vec::with_capacity(Count);

	for Each in &Container.Entries {
		let Text = Rewrite_Range(Source, Each.Start, Each.End, All);

		Texts.push((Each.Key.clone(), Text));
	}

	let mut Order:Vec<usize> = (0..Count).collect();

	Order.sort_by(|Left, Right| Texts[*Left].0.cmp(&Texts[*Right].0));

	let mut Out = Hosted::Text::Builder::New();

	for Slot in 0..Count {
		Out.Text(&Texts[Order[Slot]].1);

		match Slot + 1 < Count {
			true => {
				Out.Text(
					Source
						.get(
							Container.Entries[Slot].End
								..Container.Entries[Slot + 1].Start,
						)
						.unwrap_or(""),
				);
			},

			false => {},
		}
	}

	Out.Finish()
}

/// The directory names this pass never rewrites, at any depth.
const Exclude:[&str; 15] = [
	"Archive",

	"Dependency",

	"Documentation",

	"Generated",

	"Target",

	"target",

	"node_modules",

	".git",

	".generated",

	"gen",

	"autogenerated",

	"build",

	"bin",

	".fingerprint",

	"incremental",
];

/// Whether a path is outside every excluded directory.
fn Keep(At:&Path) -> bool {

	At.components().all(|Each| {
		match Each {
			std::path::Component::Normal(Name) => {
				match Name.to_str() {
					Some(Name) => !Exclude.contains(&Name),

					None => true,
				}
			},

			_ => true,
		}
	})
}

/// The outcome of a pass that rewrote the file.
fn Changed(Target:&Target::Struct) -> Outcome::Struct {

	Outcome::Struct {
		Changed:true,

		Kind:Target.Kind,

		Path:Target.Path.clone(),

		Skipped:false,
	}
}

/// The outcome of a pass that found nothing to change.
fn Unchanged(Target:&Target::Struct) -> Outcome::Struct {

	Outcome::Struct {
		Changed:false,

		Kind:Target.Kind,

		Path:Target.Path.clone(),

		Skipped:false,
	}
}

/// The outcome of a pass that left a file alone.
fn Skipped(Target:&Target::Struct) -> Outcome::Struct {

	Outcome::Struct {
		Changed:false,

		Kind:Target.Kind,

		Path:Target.Path.clone(),

		Skipped:true,
	}
}

/// The source type a path's extension names, or `None` for a non-script.
fn Language(Path:&Path) -> Option<oxc_span::SourceType> {

	match Path.extension().and_then(|Each| Each.to_str()) {
		Some("ts" | "mts" | "cts") => Some(oxc_span::SourceType::ts()),

		Some("tsx") => Some(oxc_span::SourceType::tsx()),

		Some("js" | "mjs" | "cjs") => Some(oxc_span::SourceType::unambiguous()),

		Some("jsx") => Some(oxc_span::SourceType::jsx()),

		_ => None,
	}
}

#[cfg(test)]
mod Tests {
	use super::*;

	/// Sort the keys of a Rust source with a `.rs` test path.
	fn Rust(Source:&str) -> String {
		Transform_Rust(Source, Path::new("Test.rs"))
	}

	/// Sort the keys of a script source with a `.ts` test path.
	fn Script(Source:&str) -> String {
		Transform_TypeScript(Source, Path::new("Test.ts"))
	}

	/// A flat `json!` object is sorted by key.
	#[test]
	fn SortsJSONKeys() {
		let Source = "fn f() {\n\tlet X = json!({\n\t\t\"b\": 1,\n\t\t\"a\": \
		              2\n\t});\n}\n";

		let Expected = "fn f() {\n\tlet X = json!({\n\t\t\"a\": \
		                2,\n\t\t\"b\": 1\n\t});\n}\n";

		assert_eq!(Rust(Source), Expected);
	}

	/// A nested `json!` object is sorted at both levels.
	#[test]
	fn SortsNestedJSONKeys() {
		let Source = "fn f() { let X = json!({ \"b\": { \"y\": 1, \"x\": 2 }, \
		              \"a\": 3 }); }\n";

		let Expected = "fn f() { let X = json!({ \"a\": 3, \"b\": { \"x\": 2, \
		                \"y\": 1 } }); }\n";

		assert_eq!(Rust(Source), Expected);
	}

	/// A Rust struct literal keeps its source order.
	#[test]
	fn KeepsStructLiteralOrder() {
		// Field order in a Rust struct literal is evaluation order: never sort
		// it.
		let Source = "fn f() { let X = Opts { Z:1, A:2, M:3 }; }\n";

		assert_eq!(Rust(Source), Source);
	}

	/// A flat TypeScript object is sorted by key.
	#[test]
	fn SortsTypeScriptObjectKeys() {
		let Source = "const X = { b: 1, a: 2 };\n";

		let Expected = "const X = { a: 2, b: 1 };\n";

		assert_eq!(Script(Source), Expected);
	}

	/// A nested TypeScript object is sorted at both levels.
	#[test]
	fn SortsNestedTypeScriptObjectKeys() {
		let Source = "const X = { b: { y: 1, x: 2 }, a: 3 };\n";

		let Expected = "const X = { a: 3, b: { x: 2, y: 1 } };\n";

		assert_eq!(Script(Source), Expected);
	}

	/// A `serde_json::json!` object with nested objects and arrays sorts at
	/// every level.
	#[test]
	fn SortsTheUserExample() {
		let Source = "fn f() {\n\tlet Tsconfig = serde_json::json!({\n\t\t\"extends\": \
			 EditorAbs.join(\"src\").join(\"tsconfig.json\").\
			 to_string_lossy(),\n\t\t\"exclude\": [\"**/test/**\", \
			 \"**/*.test.ts\"],\n\t\t\"compilerOptions\": {\n\t\t\t\"types\": \
			 Types,\n\t\t\t\"typeRoots\": [\"./node_modules/@types\", \
			 \"./node_modules\"],\n\t\t\t\"rootDir\": \
			 EditorAbs.join(\"src\").to_string_lossy(),\n\t\t\t\"noEmit\": \
			 true\n\t\t}\n\t});\n}\n";

		let Expected = "fn f() {\n\tlet Tsconfig = \
		                serde_json::json!({\n\t\t\"compilerOptions\": \
		                {\n\t\t\t\"noEmit\": true,\n\t\t\t\"rootDir\": \
		                EditorAbs.join(\"src\").to_string_lossy(),\n\t\t\t\"\
		                typeRoots\": [\"./node_modules/@types\", \
		                \"./node_modules\"],\n\t\t\t\"types\": \
		                Types\n\t\t},\n\t\t\"exclude\": [\"**/test/**\", \
		                \"**/*.test.ts\"],\n\t\t\"extends\": \
		                EditorAbs.join(\"src\").join(\"tsconfig.json\").\
		                to_string_lossy()\n\t});\n}\n";

		assert_eq!(Rust(Source), Expected);
	}

	/// A TypeScript object with a spread property is left alone.
	#[test]
	fn KeepsSpreadObjectAlone() {
		let Source = "const X = { b: 1, ...Y };\n";

		assert_eq!(Script(Source), Source);
	}

	/// A leading comment moves with the key it documents.
	#[test]
	fn CommentsTravelWithTheirKey() {
		let Source = "fn f() {\n\tlet X = json!({\n\t\t// about b\n\t\t\"b\": \
		              1,\n\t\t// about a\n\t\t\"a\": 2\n\t});\n}\n";

		let Expected = "fn f() {\n\tlet X = json!({\n\t\t// about \
		                a\n\t\t\"a\": 2,\n\t\t// about b\n\t\t\"b\": \
		                1\n\t});\n}\n";

		assert_eq!(Rust(Source), Expected);
	}
}
