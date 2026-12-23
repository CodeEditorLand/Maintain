//! # Derive::Relay: Cocoon Relay's hand-authored method table read as data
//!
//! ## Contract
//!
//! - `Table::Fn(Text, Path) -> Result<Table::Struct, Vec<String>>`: parses
//!   `Protocol/Relay.ts` and reads the `MethodTable` object literal
//!   (`<Shape>/$<method>` -> Mountain wire name), the `ScmSurfaces` set and the
//!   `AmbiguousNames` set as owned records in source order.
//! - `MUST` read every key and value from the object literal itself, never by
//!   scanning the text (mechanism: `Editor::Parse::Fn` over `Program.body`).
//! - `MUST` split a key at its first `/` into `Shape` and `Method`; a key
//!   without `/` is refused with `Err` (mechanism: `split_once`).
//! - Refuses a `MethodTable` property whose key or value is not a string
//!   literal, a missing `MethodTable` declaration, and a `ScmSurfaces` or
//!   `AmbiguousNames` declaration that is not `new Set(["..."])` (mechanism:
//!   `Result` and `match`).
//! - `Fallback(Table, Surface, Method) -> String`: mirrors `RelayMethod`: table
//!   hit, then `$scm:` + stripped method for `ScmSurfaces`, then
//!   `<Shape>.<stripped>` for `AmbiguousNames`, else the stripped method.
//! - `MainContext::Fn(Text, Path) -> Result<MainContext::Struct, Vec<String>>`:
//!   reads `Generated/MainContext.ts` `MAIN_CONTEXT_ROWS` shape names and
//!   `MAIN_CONTEXT_METHODS` rows into `Shape -> {Method}` and the method-row
//!   count, so an empty shape still counts as a declared shape.
//! - `Channel::Fn`, `Claims::Fn`, `Routes::Fn`: read Common's `DefineChannels!`
//!   wires, Mountain's generated `EffectClaims::Rows` and Mountain's explicit
//!   `Routes` static literal keys.
//! - `Vocabulary::Struct::Resolve(Wire) -> Option<String>`: a wire resolves
//!   when it equals a `DefineChannels!` wire, equals an `Exact` claim, starts
//!   with a `Prefix` claim, ends with a `Suffix` claim, or equals a literal key
//!   of Mountain's `Routes` static; the returned string is the matching
//!   evidence (`Channel:<wire>`, `Claim:<Domain>:<Pattern>:<Kind>`,
//!   `Route:<wire>`).
//! - `Validate(Table, Context, Vocabulary) -> Report::Struct`: resolves every
//!   table key against `MainContext` and every table value against the wire
//!   vocabulary; a key absent from `MainContext` is reported in `Unresolved`
//!   and a value absent from the vocabulary in `Dangling`, never guessed.
//! - `MUST` preserve the table's declaration order in `Table::Struct::Entry`
//!   and in `Report::Struct::Resolved`/`Unresolved` (mechanism: `Vec` push
//!   order).
//! - Refuses an unparseable TypeScript or Rust source with `Err(Vec<String>)`
//!   prefixed with `Path` (mechanism: `Editor::Parse::Fn` and `syn`).
//!
//! ## Limits
//!
//! - Does not execute `RelayMethod` or `RelayParameters`; `Fallback` mirrors
//!   only the method-name fallback and does not read `RelayParameters`.
//! - `MainContext` reads the shape names from `MAIN_CONTEXT_ROWS` and the
//!   method rows from `MAIN_CONTEXT_METHODS`; the other shape metadata is not
//!   carried.
//! - `Channel` reads only top-level string literals of the first
//!   `DefineChannels!` invocation; macro-generated wires are invisible.
//! - `Claims` reads only the `Rows` const of `EffectClaims.rs`; `Claims`,
//!   `Kinds`, `Matches` and `Domain` helpers are not evaluated.
//! - `Routes` reads only string literals of the `Routes` static; a
//!   `Store::Vocabulary::IPC::<Name>` path key is not resolved to its wire.
//! - Does not validate a key against Rest's protocol facts beyond the generated
//!   `MainContext` table; an absent key is reported, never inferred. The five
//!   legacy keys `MainThreadOutputServiceShape/$show`,
//!   `MainThreadQuickOpenShape/$showInputBox`,
//!   `MainThreadTerminalServiceShape/$resize`,
//!   `MainThreadTextEditorsShape/$showTextDocument` and
//!   `MainThreadWorkspaceShape/$saveAs` are absent from Rest's
//!   `proxies.json`/`schemas.json`, so they are reported unresolved while their
//!   wire values still resolve against Mountain's vocabulary.
//!
//! Cohesive mechanism: `Table`, `MainContext`, `Channel`, `Claims`, `Routes`,
//! `Vocabulary` and `Validate` are one derivation and its gate; `Fallback` is
//! the pure mirror of the TypeScript fallback the table feeds.

use oxc_ast::ast;

/// Strip the wrappers a TypeScript initializer carries.
///
/// `satisfies`, `as` and parentheses are transparent for finding the object
/// or array literal an initializer holds.
fn Unwrap<'a>(Value:&'a ast::Expression<'a>) -> &'a ast::Expression<'a> {
	match Value {
		ast::Expression::TSSatisfiesExpression(Each) => {
			Unwrap(&Each.expression)
		},

		ast::Expression::TSAsExpression(Each) => Unwrap(&Each.expression),

		ast::Expression::ParenthesizedExpression(Each) => {
			Unwrap(&Each.expression)
		},

		_ => Value,
	}
}

/// One `MethodTable` entry (`<Shape>/$<method>` -> Mountain wire name).
pub mod Entry {
	/// One table row in declaration order.
	pub struct Struct {
		/// The exact object key, `<Shape>/$<method>`.
		pub Key:String,

		/// The shape part of the key.
		pub Shape:String,

		/// The method part of the key, including its leading `$`.
		pub Method:String,

		/// The Mountain wire method name the key maps to.
		pub Wire:String,
	}
}

/// The hand-authored `MethodTable` and the two fallback sets beside it.
pub mod Table {
	use std::collections::BTreeSet;

	use oxc_ast::ast;

	use crate::Derive::Editor::Parse;
	use super::{Entry, Unwrap};

	/// The extracted table and fallback sets.
	pub struct Struct {
		/// Every `MethodTable` row in declaration order.
		pub Entry:Vec<Entry::Struct>,

		/// The shapes whose unmapped `$method` calls use the `$scm:` prefix.
		pub ScmSurfaces:BTreeSet<String>,

		/// The stripped method names that fall back to `<Shape>.<name>`.
		pub Ambiguous:BTreeSet<String>,
	}

	/// Read `Protocol/Relay.ts`'s `MethodTable`, `ScmSurfaces` and
	/// `AmbiguousNames`.
	///
	/// # Errors
	///
	/// Returns `Err` when `Text` does not parse, the `MethodTable` declaration
	/// is missing, a table key or value is not a string literal, a key has no
	/// `/`, or a fallback set is not `new Set(["...", ...])`.
	pub fn Fn(Text:&str, Path:&str) -> Result<Struct, Vec<String>> {
		Parse::Fn(Text, Path, Extractor { Path })
	}

	/// The selection pass.
	struct Extractor<'a> {
		/// The repository-relative path, for refusal messages.
		Path:&'a str,
	}

	impl Parse::Visit<Struct> for Extractor<'_> {
		fn Fn(&self, Program:&ast::Program<'_>) -> Result<Struct, Vec<String>> {
			let mut Entry:Vec<Entry::Struct> = Vec::new();

			let mut ScmSurfaces:BTreeSet<String> = BTreeSet::new();

			let mut Ambiguous:BTreeSet<String> = BTreeSet::new();

			let mut Found = false;

			for Statement in &Program.body {
				let Declaration = match Statement {
					ast::Statement::VariableDeclaration(Value) => Some(Value),

					ast::Statement::ExportDeclaration(Export) => {
						match &Export.declaration {
							ast::Declaration::VariableDeclaration(Value) => {
								Some(Value)
							},

							_ => None,
						}
					},

					_ => None,
				};

				let Some(Declaration) = Declaration else {
					continue;
				};

				ReadDeclaration(
					Declaration,
					self.Path,
					&mut Entry,
					&mut ScmSurfaces,
					&mut Ambiguous,
					&mut Found,
				)?;
			}

			if !Found {
				return Err(vec![format!(
					"{}: no `MethodTable` declaration",
					self.Path
				)]);
			}

			Ok(Struct { Ambiguous, Entry, ScmSurfaces })
		}
	}

	/// Read the `MethodTable`, `ScmSurfaces` and `AmbiguousNames` declarators.
	fn ReadDeclaration(
		Declaration:&ast::VariableDeclaration<'_>,

		Path:&str,

		Entry:&mut Vec<Entry::Struct>,

		ScmSurfaces:&mut BTreeSet<String>,

		Ambiguous:&mut BTreeSet<String>,

		Found:&mut bool,
	) -> Result<(), Vec<String>> {
		for Declarator in &Declaration.declarations {
			let Name = match &Declarator.id {
				ast::BindingPattern::BindingIdentifier(Identifier) => {
					Identifier.name.as_str()
				},

				_ => continue,
			};

			match Name {
				"MethodTable" => {
					*Found = true;

					ReadTable(Declarator, Path, Entry)?;
				},

				"ScmSurfaces" => {
					*ScmSurfaces = ReadSet(Declarator, Path, Name)?;
				},

				"AmbiguousNames" => {
					*Ambiguous = ReadSet(Declarator, Path, Name)?;
				},

				_ => {},
			}
		}

		Ok(())
	}

	/// Read the `MethodTable` object literal one declarator binds.
	fn ReadTable(
		Declarator:&ast::VariableDeclarator<'_>,

		Path:&str,

		Entry:&mut Vec<Entry::Struct>,
	) -> Result<(), Vec<String>> {
		let Some(Init) = &Declarator.init else {
			return Err(vec![format!(
				"{Path}: `MethodTable` is not an object literal"
			)]);
		};

		let ast::Expression::ObjectExpression(Object) = Unwrap(Init) else {
			return Err(vec![format!(
				"{Path}: `MethodTable` is not an object literal"
			)]);
		};

		for Property in &Object.properties {
			let ast::ObjectPropertyKind::ObjectProperty(Property) = Property
			else {
				continue;
			};

			let Key = match &Property.key {
				ast::PropertyKey::StringLiteral(Text) => {
					Text.value.as_str().map(str::to_string)
				},

				ast::PropertyKey::StaticIdentifier(Identifier) => {
					Some(Identifier.name.as_str().to_string())
				},

				_ => None,
			};

			let Some(Key) = Key else {
				return Err(vec![format!(
					"{Path}: a `MethodTable` key is not a string literal"
				)]);
			};

			let Wire = match &Property.value {
				ast::Expression::StringLiteral(Text) => {
					Text.value.as_str().map(str::to_string)
				},

				_ => None,
			};

			let Some(Wire) = Wire else {
				return Err(vec![format!(
					"{Path}: `{Key}` is not mapped to a string literal"
				)]);
			};

			let Some((Shape, Method)) = Key.split_once('/') else {
				return Err(vec![format!(
					"{Path}: `{Key}` is not `<Shape>/$<method>`"
				)]);
			};

			let Shape = Shape.to_string();

			let Method = Method.to_string();

			Entry.push(Entry::Struct { Key, Method, Shape, Wire });
		}

		Ok(())
	}

	/// Read one `new Set(["..."])` declaration.
	fn ReadSet(
		Declarator:&ast::VariableDeclarator<'_>,

		Path:&str,

		Name:&str,
	) -> Result<BTreeSet<String>, Vec<String>> {
		let Some(ast::Expression::NewExpression(New)) = &Declarator.init else {
			return Err(vec![format!(
				"{Path}: `{Name}` is not a `new Set(...)` declaration"
			)]);
		};

		let ast::Expression::Identifier(Callee) = &New.callee else {
			return Err(vec![format!(
				"{Path}: `{Name}` is not constructed by `Set`"
			)]);
		};

		if Callee.name.as_str() != "Set" {
			return Err(vec![format!(
				"{Path}: `{Name}` is not constructed by `Set`"
			)]);
		}

		let Some(ast::Argument::ArrayExpression(Array)) = New.arguments.first()
		else {
			return Err(vec![format!(
				"{Path}: `{Name}` has no array literal argument"
			)]);
		};

		let mut Out:BTreeSet<String> = BTreeSet::new();

		for Element in &Array.elements {
			let ast::ArrayExpressionElement::StringLiteral(Text) = Element
			else {
				continue;
			};

			if let Some(Value) = Text.value.as_str() {
				Out.insert(Value.to_string());
			}
		}

		Ok(Out)
	}
}

/// `Generated/MainContext.ts` read as shape -> method rows.
pub mod MainContext {
	use std::collections::{BTreeMap, BTreeSet};

	use oxc_ast::ast;

	use crate::Derive::Editor::Parse;
	use super::Unwrap;

	/// The generated MainContext method index.
	pub struct Struct {
		/// Each generated shape and its declared `$` methods (empty when the
		/// shape declares none).
		pub Shapes:BTreeMap<String, BTreeSet<String>>,

		/// The number of `MAIN_CONTEXT_METHODS` rows read.
		pub Methods:usize,
	}

	/// Read the `MAIN_CONTEXT_ROWS` shape names and the `MAIN_CONTEXT_METHODS`
	/// rows of `Generated/MainContext.ts`.
	///
	/// # Errors
	///
	/// Returns `Err` when `Text` does not parse, either array is missing, or a
	/// method row has no string `Shape` or `Method`.
	pub fn Fn(Text:&str, Path:&str) -> Result<Struct, Vec<String>> {
		Parse::Fn(Text, Path, Extractor { Path })
	}

	/// The selection pass.
	struct Extractor<'a> {
		/// The repository-relative path, for refusal messages.
		Path:&'a str,
	}

	impl Parse::Visit<Struct> for Extractor<'_> {
		fn Fn(&self, Program:&ast::Program<'_>) -> Result<Struct, Vec<String>> {
			let mut MethodRows:Option<&ast::ArrayExpression<'_>> = None;

			let mut ShapeRows:Option<&ast::ArrayExpression<'_>> = None;

			for Statement in &Program.body {
				let Declaration = match Statement {
					ast::Statement::VariableDeclaration(Value) => Some(Value),

					ast::Statement::ExportDeclaration(Export) => {
						match &Export.declaration {
							ast::Declaration::VariableDeclaration(Value) => {
								Some(Value)
							},

							_ => None,
						}
					},

					_ => None,
				};

				let Some(Declaration) = Declaration else {
					continue;
				};

				for Declarator in &Declaration.declarations {
					let Name = match &Declarator.id {
						ast::BindingPattern::BindingIdentifier(Identifier) => {
							Identifier.name.as_str()
						},

						_ => continue,
					};

					if Name != "MAIN_CONTEXT_METHODS" {
						if Name == "MAIN_CONTEXT_ROWS" {
							if let Some(Init) = &Declarator.init {
								if let ast::Expression::ArrayExpression(Array) =
									Unwrap(Init)
								{
									ShapeRows = Some(Array);
								}
							}
						}

						continue;
					}

					if let Some(Init) = &Declarator.init {
						if let ast::Expression::ArrayExpression(Array) =
							Unwrap(Init)
						{
							MethodRows = Some(Array);
						}
					}
				}
			}

			let Some(MethodRows) = MethodRows else {
				return Err(vec![format!(
					"{}: no `MAIN_CONTEXT_METHODS` array",
					self.Path
				)]);
			};

			let Some(ShapeRows) = ShapeRows else {
				return Err(vec![format!(
					"{}: no `MAIN_CONTEXT_ROWS` array",
					self.Path
				)]);
			};

			let mut Shapes:BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

			for Element in &ShapeRows.elements {
				let ast::ArrayExpressionElement::ObjectExpression(Object) =
					Element
				else {
					continue;
				};

				if let Some(Shape) = ObjectString(Object, "Shape") {
					Shapes.entry(Shape).or_default();
				}
			}

			let mut Methods = 0usize;

			for Element in &MethodRows.elements {
				let ast::ArrayExpressionElement::ObjectExpression(Object) =
					Element
				else {
					continue;
				};

				let Shape = ObjectString(Object, "Shape");

				let Method = ObjectString(Object, "Method");

				match (Shape, Method) {
					(Some(Shape), Some(Method)) => {
						Shapes.entry(Shape).or_default().insert(Method);

						Methods += 1;
					},

					_ => {
						return Err(vec![format!(
							"{}: a `MAIN_CONTEXT_METHODS` row has no \
							 string `Shape`/`Method`",
							self.Path
						)]);
					},
				}
			}

			Ok(Struct { Methods, Shapes })
		}
	}

	/// One named string property of an object literal.
	fn ObjectString(
		Object:&ast::ObjectExpression<'_>,

		Name:&str,
	) -> Option<String> {
		for Property in &Object.properties {
			let ast::ObjectPropertyKind::ObjectProperty(Property) = Property
			else {
				continue;
			};

			let Key = match &Property.key {
				ast::PropertyKey::StaticIdentifier(Identifier) => {
					Identifier.name.as_str()
				},

				ast::PropertyKey::StringLiteral(Text) => {
					Text.value.as_str().unwrap_or("")
				},

				_ => continue,
			};

			if Key != Name {
				continue;
			}

			if let ast::Expression::StringLiteral(Text) = &Property.value {
				if let Some(Value) = Text.value.as_str() {
					return Some(Value.to_string());
				}
			}
		}

		None
	}
}

/// One `EffectClaims::Rows` claim.
pub mod Claim {
	/// One `(Domain, Pattern, Kind)` row.
	pub struct Struct {
		/// The owning effect domain.
		pub Domain:String,

		/// The exact, prefix or suffix method pattern.
		pub Pattern:String,

		/// The match kind: `Exact`, `Prefix`, `Suffix` or `Gate`.
		pub Kind:String,
	}
}

/// Common's `DefineChannels!` wires.
pub mod Channel {
	use std::collections::BTreeSet;

	/// Read every string literal of the first `DefineChannels!` invocation.
	///
	/// # Errors
	///
	/// Returns `Err` when `Text` does not parse or no `DefineChannels!`
	/// invocation exists.
	pub fn Fn(Text:&str, Path:&str) -> Result<BTreeSet<String>, Vec<String>> {
		let File = syn::parse_file(Text)
			.map_err(|Cause| vec![format!("{Path}: {Cause}")])?;

		for Item in &File.items {
			let syn::Item::Macro(Each) = Item else {
				continue;
			};

			// A `macro_rules! DefineChannels` definition is also an
			// `Item::Macro`; its `ident` is set, while an invocation's is not.
			if Each.ident.is_some() {
				continue;
			}

			if !Each
				.mac
				.path
				.segments
				.last()
				.map(|Segment| Segment.ident == "DefineChannels")
				.unwrap_or(false)
			{
				continue;
			}

			let mut Wires:BTreeSet<String> = BTreeSet::new();

			for Tree in Each.mac.tokens.clone() {
				let proc_macro2::TokenTree::Literal(Value) = Tree else {
					continue;
				};

				if let Ok(syn::Lit::Str(Text)) =
					syn::parse2::<syn::Lit>(proc_macro2::TokenStream::from(
						proc_macro2::TokenTree::Literal(Value),
					)) {
					Wires.insert(Text.value());
				}
			}

			return Ok(Wires);
		}

		Err(vec![format!("{Path}: no `DefineChannels!` invocation")])
	}
}

/// Mountain's generated `EffectClaims::Rows`.
pub mod Claims {
	use super::Claim;

	/// Read every `(Domain, Pattern, Kind)` row of the `Rows` const.
	///
	/// # Errors
	///
	/// Returns `Err` when `Text` does not parse, the `Rows` const is missing,
	/// or a row is not a three-string tuple.
	pub fn Fn(Text:&str, Path:&str) -> Result<Vec<Claim::Struct>, Vec<String>> {
		let File = syn::parse_file(Text)
			.map_err(|Cause| vec![format!("{Path}: {Cause}")])?;

		for Item in &File.items {
			let syn::Item::Const(Constant) = Item else {
				continue;
			};

			if Constant.ident != "Rows" {
				continue;
			}

			let Array = match &*Constant.expr {
				syn::Expr::Reference(Reference) => {
					match &*Reference.expr {
						syn::Expr::Array(Array) => Array,

						_ => {
							return Err(vec![format!(
								"{Path}: `Rows` is not an array reference"
							)]);
						},
					}
				},

				syn::Expr::Array(Array) => Array,

				_ => {
					return Err(vec![format!(
						"{Path}: `Rows` is not an array"
					)]);
				},
			};

			let mut Out:Vec<Claim::Struct> = Vec::new();

			for Element in &Array.elems {
				let syn::Expr::Tuple(Tuple) = Element else {
					return Err(vec![format!(
						"{Path}: a `Rows` element is not a tuple"
					)]);
				};

				let Parts:Vec<String> = Tuple
					.elems
					.iter()
					.map(|Part| {
						match Part {
							syn::Expr::Lit(Literal) => {
								match &Literal.lit {
									syn::Lit::Str(Text) => Some(Text.value()),

									_ => None,
								}
							},

							_ => None,
						}
					})
					.collect::<Option<Vec<String>>>()
					.ok_or_else(|| {
						vec![format!(
							"{Path}: a `Rows` tuple element is not a \
							 string literal"
						)]
					})?;

				if Parts.len() != 3 {
					return Err(vec![format!(
						"{Path}: a `Rows` tuple has {} elements",
						Parts.len()
					)]);
				}

				Out.push(Claim::Struct {
					Domain:Parts[0].clone(),

					Kind:Parts[2].clone(),

					Pattern:Parts[1].clone(),
				});
			}

			return Ok(Out);
		}

		Err(vec![format!("{Path}: no `Rows` const")])
	}
}

/// Mountain's explicit `Routes` static literal keys.
pub mod Routes {
	use std::collections::BTreeSet;

	use syn::visit::{self, Visit};

	/// Read every string literal inside the `Routes` static initialiser.
	///
	/// # Errors
	///
	/// Returns `Err` when `Text` does not parse or no `Routes` static exists.
	pub fn Fn(Text:&str, Path:&str) -> Result<BTreeSet<String>, Vec<String>> {
		let File = syn::parse_file(Text)
			.map_err(|Cause| vec![format!("{Path}: {Cause}")])?;

		for Item in &File.items {
			let syn::Item::Static(Static) = Item else {
				continue;
			};

			if Static.ident != "Routes" {
				continue;
			}

			let mut Visitor = Literals(BTreeSet::new());

			Visitor.visit_expr(&Static.expr);

			return Ok(Visitor.0);
		}

		Err(vec![format!("{Path}: no `Routes` static")])
	}

	/// Collect every string literal of one expression.
	struct Literals(BTreeSet<String>);

	impl<'ast> Visit<'ast> for Literals {
		fn visit_lit_str(&mut self, Node:&'ast syn::LitStr) {
			self.0.insert(Node.value());

			visit::visit_lit_str(self, Node);
		}
	}
}

/// The Mountain wire vocabulary a table value resolves against.
pub mod Vocabulary {
	use std::collections::BTreeSet;

	use super::Claim;

	/// Channel wires, effect claims and explicit route keys.
	pub struct Struct {
		/// Wires declared by Common's `DefineChannels!`.
		pub Channel:BTreeSet<String>,

		/// Claims declared by Mountain's generated `EffectClaims::Rows`.
		pub Claims:Vec<Claim::Struct>,

		/// Literal keys declared by Mountain's explicit `Routes` static.
		pub Routes:BTreeSet<String>,
	}

	/// Assemble one vocabulary from its three sources.
	pub fn Fn(
		Channel:BTreeSet<String>,

		Claims:Vec<Claim::Struct>,

		Routes:BTreeSet<String>,
	) -> Struct {
		Struct { Channel, Claims, Routes }
	}

	impl Struct {
		/// Resolve one wire method name to its matching vocabulary evidence.
		pub fn Resolve(&self, Wire:&str) -> Option<String> {
			if self.Channel.contains(Wire) {
				return Some(format!("Channel:{Wire}"));
			}

			for Each in &self.Claims {
				let Matched = match Each.Kind.as_str() {
					"Exact" => Wire == Each.Pattern.as_str(),

					"Prefix" => Wire.starts_with(Each.Pattern.as_str()),

					"Suffix" => Wire.ends_with(Each.Pattern.as_str()),

					_ => false,
				};

				if Matched {
					return Some(format!(
						"Claim:{}:{}:{}",
						Each.Domain, Each.Pattern, Each.Kind
					));
				}
			}

			if self.Routes.contains(Wire) {
				return Some(format!("Route:{Wire}"));
			}

			None
		}
	}
}

/// What one table validation found.
pub mod Report {
	/// Resolved and unresolved keys plus dangling values.
	pub struct Struct {
		/// Table keys whose shape and method both exist in `MainContext`.
		pub Resolved:Vec<String>,

		/// Table keys absent from `MainContext`, in declaration order.
		pub Unresolved:Vec<String>,

		/// `(Key, Wire)` rows whose wire resolves against no vocabulary
		/// source.
		pub Dangling:Vec<(String, String)>,

		/// `(Key, Evidence)` rows whose wire resolved.
		pub Evidence:Vec<(String, String)>,
	}
}

/// Mirror `RelayMethod`'s fallback for one surface and method.
pub fn Fallback(Table:&Table::Struct, Surface:&str, Method:&str) -> String {
	let Shape = match Surface.strip_prefix("ExtHostRPC/") {
		Some(Rest) => Rest,

		None => Surface,
	};

	let Key = format!("{Shape}/{Method}");

	if let Some(Each) = Table.Entry.iter().find(|Each| Each.Key == Key) {
		return Each.Wire.clone();
	}

	if Table.ScmSurfaces.contains(Shape) && Method.starts_with('$') {
		return format!("$scm:{}", &Method[1..]);
	}

	let Stripped = Method.strip_prefix('$').unwrap_or(Method);

	if Table.Ambiguous.contains(Stripped) {
		return format!("{Shape}.{Stripped}");
	}

	Stripped.to_string()
}

/// Validate every table key against `MainContext` and every value against the
/// wire vocabulary.
pub fn Validate(
	Table:&Table::Struct,

	Context:&MainContext::Struct,

	Vocabulary:&Vocabulary::Struct,
) -> Report::Struct {
	let mut Resolved:Vec<String> = Vec::new();

	let mut Unresolved:Vec<String> = Vec::new();

	let mut Dangling:Vec<(String, String)> = Vec::new();

	let mut Evidence:Vec<(String, String)> = Vec::new();

	for Each in &Table.Entry {
		let InContext = Context
			.Shapes
			.get(&Each.Shape)
			.map(|Methods| Methods.contains(&Each.Method))
			.unwrap_or(false);

		match InContext {
			true => Resolved.push(Each.Key.clone()),

			false => Unresolved.push(Each.Key.clone()),
		}

		match Vocabulary.Resolve(&Each.Wire) {
			Some(Proof) => {
				Evidence.push((Each.Key.clone(), Proof));
			},

			None => {
				Dangling.push((Each.Key.clone(), Each.Wire.clone()));
			},
		}
	}

	Report::Struct { Dangling, Evidence, Resolved, Unresolved }
}
