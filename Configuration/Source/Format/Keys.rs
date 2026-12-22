//! # Format::Keys: sort the keys of object-like literals
//!
//! ## Contract
//!
//! - `Rust(Target:&Target::Struct) -> Type<Outcome::Struct>`: sort the keys of
//!   `json!({ ... })` maps in one Rust file and return the outcome.
//! - `TypeScript(Target:&Target::Struct) -> Type<Outcome::Struct>`: sort the
//!   keys of object literals in one script file and return the outcome.
//! - `Transform_Rust(Source:&str, _Path:&Path) -> String`: the sorted Rust
//!   text, or the source unchanged when it does not parse.
//! - `MUST` delegate the TypeScript transform and the shared slot-preserving
//!   sort to `Style::Keys` so `dum Format` and the emitters agree.
//! - Refuses a path under an `Exclude` directory and a file that is not UTF-8
//!   by reporting `Skipped` (mechanism: `Keep`, `from_utf8`).
//!
//! ## Limits
//!
//! - Sorts `json!` maps only, not struct literals or `serde_json::Map`
//!   construction.
//! - Does not normalise spacing or indentation; `rustfmt` and Prettier do that
//!   afterwards.
//!
//! Because: the shared sort lives in `Style`; this module owns only the Rust
//! AST walk and the file boundary.

use std::{fs, path::Path};

use Style::Keys::{Container, Entry, Literal_Key};

pub use Style::Keys::{Is_Script, Own_Line, Transform_TypeScript};

use crate::{
	Format::{Outcome, Target},
	Runtime::Error::Result::Type,
};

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

/// Read, transform, and write back when the text changed.
fn Apply(
	Target:&Target::Struct,

	Transform:fn(&str, &Path) -> String,
) -> Type<Outcome::Struct> {

	match Keep(&Target.Path) {
		true => {},

		false => return Ok(Outcome::Struct::Skipped(Target)),
	}

	let Bytes = fs::read(&Target.Path)?;

	let Text = match std::str::from_utf8(&Bytes) {
		Ok(Each) => Each,

		Err(_) => return Ok(Outcome::Struct::Skipped(Target)),
	};

	let Done = Transform(Text, &Target.Path);

	match Done == Text {
		true => Ok(Outcome::Struct::Unchanged(Target)),

		false => {
			fs::write(&Target.Path, Done.as_bytes())?;

			Ok(Outcome::Struct::Changed(Target))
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

	Style::Keys::Sort(Source, &Comments, Collector.Containers)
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

			match Eliminate::Transform::Span::Fn(
				match First.join(Last) {
					Some(Each) => Each,

					None => return,
				},

				self.Source,
			) {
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

#[cfg(test)]
mod Tests {
	use super::*;

	/// Sort the keys of a Rust source with a `.rs` test path.
	fn Rust(Source:&str) -> String {
		Transform_Rust(Source, Path::new("Test.rs"))
	}

	/// A flat `json!` object is sorted by key.
	#[test]
	fn SortsJSONKeys() {
		assert_eq!(
			Rust(
				"fn f() {\n\tlet X = json!({\n\t\t\"b\": 1,\n\t\t\"a\": \
		              2\n\t});\n}\n"
			),

			"fn f() {\n\tlet X = json!({\n\t\t\"a\": \
		                2,\n\t\t\"b\": 1\n\t});\n}\n"
		);
	}

	/// A nested `json!` object is sorted at both levels.
	#[test]
	fn SortsNestedJSONKeys() {
		assert_eq!(
			Rust(
				"fn f() { let X = json!({ \"b\": { \"y\": 1, \"x\": 2 }, \
		              \"a\": 3 }); }\n"
			),

			"fn f() { let X = json!({ \"a\": 3, \"b\": { \"x\": 2, \
		                \"y\": 1 } }); }\n"
		);
	}

	/// A Rust struct literal keeps its source order.
	#[test]
	fn KeepsStructLiteralOrder() {
		// Field order in a Rust struct literal is evaluation order: never sort
		// it.
		let Source = "fn f() { let X = Opts { Z:1, A:2, M:3 }; }\n";

		assert_eq!(Rust(Source), Source);
	}

	/// A `serde_json::json!` object with nested objects and arrays sorts at
	/// every level.
	#[test]
	fn SortsTheUserExample() {
		assert_eq!(
			Rust(
				"fn f() {\n\tlet Tsconfig = serde_json::json!({\n\t\t\"extends\": \
			 EditorAbs.join(\"src\").join(\"tsconfig.json\").\
			 to_string_lossy(),\n\t\t\"exclude\": [\"**/test/**\", \
			 \"**/*.test.ts\"],\n\t\t\"compilerOptions\": {\n\t\t\t\"types\": \
			 Types,\n\t\t\t\"typeRoots\": [\"./node_modules/@types\", \
			 \"./node_modules\"],\n\t\t\t\"rootDir\": \
			 EditorAbs.join(\"src\").to_string_lossy(),\n\t\t\t\"noEmit\": \
			 true\n\t\t}\n\t});\n}\n"
			),

			"fn f() {\n\tlet Tsconfig = \
		                serde_json::json!({\n\t\t\"compilerOptions\": \
		                {\n\t\t\t\"noEmit\": true,\n\t\t\t\"rootDir\": \
		                EditorAbs.join(\"src\").to_string_lossy(),\n\t\t\t\"\
		                typeRoots\": [\"./node_modules/@types\", \
		                \"./node_modules\"],\n\t\t\t\"types\": \
		                Types\n\t\t},\n\t\t\"exclude\": [\"**/test/**\", \
		                \"**/*.test.ts\"],\n\t\t\"extends\": \
		                EditorAbs.join(\"src\").join(\"tsconfig.json\").\
		                to_string_lossy()\n\t});\n}\n"
		);
	}

	/// A leading comment moves with the key it documents.
	#[test]
	fn CommentsTravelWithTheirKey() {
		assert_eq!(
			Rust(
				"fn f() {\n\tlet X = json!({\n\t\t// about b\n\t\t\"b\": \
		              1,\n\t\t// about a\n\t\t\"a\": 2\n\t});\n}\n"
			),

			"fn f() {\n\tlet X = json!({\n\t\t// about \
		                a\n\t\t\"a\": 2,\n\t\t// about b\n\t\t\"b\": \
		                1\n\t});\n}\n"
		);
	}
}
