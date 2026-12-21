//! # Derive::SkyChannel::Extract: channel call sites read from syntax
//!
//! ## Contract
//!
//! - `Rust(Text:&str, Path:&str, Events:&[Event::Struct]) ->
//!   Result<Vec<Emit::Struct>, Vec<String>>`: parses one Rust module and
//!   returns every call whose callee is `Emit*`/`emit`/`emit_str` (channel is
//!   the first argument) or `LogSkyEmit` (channel is the second argument),
//!   whose channel resolves to a `sky://` wire: a string literal, a
//!   `SkyEvent::Enum::<Variant>.AsStr()` path resolved through `Events`
//!   (optionally wrapped in `.to_string()`/`.to_owned()`), or a local `let`
//!   binding to one of those, in source order.
//! - `TypeScript(Text:&str, Path:&str, Events:&[Event::Struct]) ->
//!   Result<Vec<Listen::Struct>, Vec<String>>`: parses one TypeScript module
//!   and returns every `listen`/`Register` call with a `sky://` string literal
//!   plus every `SkyEvent.<Variant>` member resolved through `Events`, in
//!   source order.
//! - `Join(Emits:&[Emit::Struct], Listens:&[Listen::Struct]) ->
//!   Vec<Channel::Struct>`: folds both sides into one row per channel, in
//!   wire-name order (`BBTreeMap`), keeping the emitter files in input order.
//! - `MUST` match the callee by its identifier, never by a substring of the
//!   file text (mechanism: `syn` and OXC visitors).
//! - `MUST` ignore comments and string contents that are not call arguments
//!   (mechanism: the parsed AST has no comments and only typed arguments).
//! - Refuses a source that does not parse with `Err(Vec<String>)` prefixed with
//!   `Path` (mechanism: `syn::parse_file` and `Editor::Parse::Fn`).
//!
//! ## Limits
//!
//! - `Rust` recognises a callee path by its last segment; a macro or a function
//!   pointer that emits the channel is invisible.
//! - `Rust` accepts a method call (`self.emit(...)`) and a free/path call
//!   (`Host.EmitToRenderer(...)`), not a call whose argument is a named
//!   constant, a `format!`, or a parameter passed into the function;
//!   `LogSkyEmit` is the only wrapper whose channel argument is read.
//! - `Rust` resolves `SkyEvent::Enum::<Variant>` only when `Events` carries the
//!   variant; an unknown variant yields no emit row rather than a guess.
//! - `Rust` tracks a local `let` binding only inside the block that declares
//!   it, and does not follow a rebinding or a mutation.
//! - `Rust` descends into macro token groups whose tokens parse as a block or
//!   as match arms (`Compositional::Trigger!`, `Compositional::Lookup!`,
//!   `effect!`); a group whose DSL tokens parse as neither is descended token
//!   by token and its non-Rust tokens are skipped, so a call written in a
//!   wholly non-Rust macro grammar can still be missed.
//! - `TypeScript` resolves `SkyEvent.<Variant>` only when `Events` carries the
//!   variant; an unknown variant yields no listener row rather than a guess.
//! - `TypeScript` does not follow aliases (`const E = SkyEvent`) or computed
//!   member access (`SkyEvent[Name]`).
//! - `Join` does not prove a listener is installed; a syntactic use is the
//!   evidence it records.
//!
//! Cohesive mechanism: the two visitors, `MacroTokens` and `Join` are one
//! derivation of the channel set from its call sites; the private `Emitter`,
//! `Wire`, `Visit_Group`, `CallName`, `FirstArgument` and `Event` helpers
//! serve those passes alone.

use bbtree::unsync::BBTreeMap;

use crate::Derive::Channel::Project::Event;
use super::Project::{Channel, Emit, Listen};

/// Read every `sky://` emit call site in one Rust module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse.
pub fn Rust(
	Text:&str,

	Path:&str,

	Events:&[Event::Struct],
) -> Result<Vec<Emit::Struct>, Vec<String>> {
	let Source = M!(Take_Ok(syn::parse_file(Text), Each, Each, {
		return Err(vec![format!("{Path}: {Each}")]);
	}));

	let mut Collector = RustCollector {
		File:Path.to_string(),

		Found:Vec::new(),

		Events,

		Scopes:Vec::new(),
	};

	syn::visit::Visit::visit_file(&mut Collector, &Source);

	Ok(Collector.Found)
}

/// The one selection pass over a parsed Rust module.
struct RustCollector<'a> {
	/// The repository-relative file the call sites were read from.
	File:String,

	/// The emit call sites found, in source order.
	Found:Vec<Emit::Struct>,

	/// The event table that resolves a `SkyEvent::Enum::<Variant>` argument.
	Events:&'a [Event::Struct],

	/// The local `let` bindings per open block that hold a resolved wire.
	Scopes:Vec<BBTreeMap<String, String>>,
}

impl<'ast, 'a> syn::visit::Visit<'ast> for RustCollector<'a> {
	/// Record a free or path call whose callee is an emitter.
	fn visit_expr_call(&mut self, Node:&'ast syn::ExprCall) {
		let Name = match &*Node.func {
			syn::Expr::Path(Value) => {
				Value.path.segments.last().map(|Each| Each.ident.to_string())
			},

			_ => None,
		};

		if let Some(Name) = Name {
			if Name == "LogSkyEmit" {
				self.Record(&Node.args, 1);
			} else if Emitter(&Name) {
				self.Record(&Node.args, 0);
			}
		}

		syn::visit::visit_expr_call(self, Node);
	}

	/// Record a method call whose method is an emitter.
	fn visit_expr_method_call(&mut self, Node:&'ast syn::ExprMethodCall) {
		if Emitter(&Node.method.to_string()) {
			self.Record(&Node.args, 0);
		}

		syn::visit::visit_expr_method_call(self, Node);
	}

	/// Push a scope for a block, visit it, and drop its local bindings.
	fn visit_block(&mut self, Node:&'ast syn::Block) {
		self.Scopes.push(BBTreeMap::new());

		syn::visit::visit_block(self, Node);

		self.Scopes.pop();
	}

	/// Record a `let` binding whose initializer resolves to a `sky://` wire.
	fn visit_local(&mut self, Node:&'ast syn::Local) {
		if let (syn::Pat::Ident(Ident), Some(Init)) = (&Node.pat, &Node.init) {
			if let Some(Wire) = self.Wire(&Init.expr) {
				if Wire.starts_with("sky://") {
					if let Some(Scope) = self.Scopes.last_mut() {
						Scope.insert(Ident.ident.to_string(), Wire);
					}
				}
			}
		}

		syn::visit::visit_local(self, Node);
	}

	/// Descend into an expression-position macro's token stream for Rust the
	/// syntax tree cannot see (macro DSLs such as `Compositional::Trigger!`).
	fn visit_expr_macro(&mut self, Node:&'ast syn::ExprMacro) {
		MacroTokens(&Node.mac.tokens, &self.File, self.Events, &mut self.Found);

		syn::visit::visit_expr_macro(self, Node);
	}

	/// Descend into a statement-position macro's token stream.
	fn visit_stmt_macro(&mut self, Node:&'ast syn::StmtMacro) {
		MacroTokens(&Node.mac.tokens, &self.File, self.Events, &mut self.Found);

		syn::visit::visit_stmt_macro(self, Node);
	}

	/// Descend into an item-position macro's token stream.
	fn visit_item_macro(&mut self, Node:&'ast syn::ItemMacro) {
		MacroTokens(&Node.mac.tokens, &self.File, self.Events, &mut self.Found);

		syn::visit::visit_item_macro(self, Node);
	}
}

/// Descend into the groups of a macro token stream, visiting any group whose
/// tokens parse as Rust statements or as a match-arm list.
///
/// Macro DSLs carry real Rust expressions inside their tokens
/// (`Compositional::Trigger! { Rows: { "wire" => ... } }`,
/// `effect!(rt, { ... })`) and a syntax visitor cannot see inside a token
/// tree. A group that parses as a block is visited as a block; a group that
/// parses as a list of match arms is wrapped in a `match` and visited as an
/// expression; any other group is descended into token tree by token tree.
fn MacroTokens(
	Tokens:&proc_macro2::TokenStream,

	File:&str,

	Events:&[Event::Struct],

	Found:&mut Vec<Emit::Struct>,
) {
	for Tree in Tokens.clone() {
		let Group = match Tree {
			proc_macro2::TokenTree::Group(Value) => Value,

			_ => continue,
		};

		let Stream = Group.stream();

		if Visit_Group(&Stream, File, Events, Found) {
			continue;
		}

		MacroTokens(&Stream, File, Events, Found);
	}
}

/// Visit one group's tokens as a block or a match-arm list; whether it parsed.
fn Visit_Group(
	Stream:&proc_macro2::TokenStream,

	File:&str,

	Events:&[Event::Struct],

	Found:&mut Vec<Emit::Struct>,
) -> bool {
	if let Ok(Block) = syn::parse2::<syn::Block>(quote::quote! { { #Stream } })
	{
		let mut Collector = RustCollector {
			File:File.to_string(),

			Found:std::mem::take(Found),

			Events,

			Scopes:Vec::new(),
		};

		syn::visit::Visit::visit_block(&mut Collector, &Block);

		*Found = Collector.Found;

		return true;
	}

	if let Ok(Expression) =
		syn::parse2::<syn::Expr>(quote::quote! { match __Land { #Stream } })
	{
		let mut Collector = RustCollector {
			File:File.to_string(),

			Found:std::mem::take(Found),

			Events,

			Scopes:Vec::new(),
		};

		syn::visit::Visit::visit_expr(&mut Collector, &Expression);

		*Found = Collector.Found;

		return true;
	}

	false
}

impl RustCollector<'_> {
	/// Record one call when its argument at `Index` resolves to a `sky://`
	/// wire.
	fn Record(
		&mut self,

		Arguments:&syn::punctuated::Punctuated<syn::Expr, syn::Token![,]>,

		Index:usize,
	) {
		let Wire = match Arguments
			.iter()
			.nth(Index)
			.and_then(|Each| self.Wire(Each))
		{
			Some(Value) => Value,

			None => return,
		};

		if !Wire.starts_with("sky://") {
			return;
		}

		self.Found.push(Emit::Struct { File:self.File.clone(), Name:Wire });
	}

	/// The `sky://` wire an expression resolves to, when it resolves.
	fn Wire(&self, Expression:&syn::Expr) -> Option<String> {
		match Expression {
			syn::Expr::Lit(_) => crate::Derive::Table::Str::Fn(Expression),

			syn::Expr::Paren(Value) => self.Wire(&Value.expr),

			syn::Expr::Reference(Value) => self.Wire(&Value.expr),

			syn::Expr::MethodCall(Value) => {
				match Value.method.to_string().as_str() {
					"AsStr" | "to_string" | "to_owned" => {
						self.Wire(&Value.receiver)
					},

					_ => None,
				}
			},

			syn::Expr::Path(Value) => {
				let Segments:Vec<String> = Value
					.path
					.segments
					.iter()
					.map(|Each| Each.ident.to_string())
					.collect();

				if Segments.len() == 1 {
					return self
						.Scopes
						.iter()
						.rev()
						.find_map(|Each| Each.get(&Segments[0]).cloned());
				}

				if Segments.len() >= 2 && Segments[Segments.len() - 2] == "Enum"
				{
					let Variant = &Segments[Segments.len() - 1];

					return self
						.Events
						.iter()
						.find(|Each| &Each.Variant == Variant)
						.map(|Each| Each.Wire.clone());
				}

				None
			},

			_ => None,
		}
	}
}

/// Whether one callee identifier is an emitter call.
fn Emitter(Name:&str) -> bool {
	Name.starts_with("Emit") || Name == "emit" || Name == "emit_str"
}

/// Read every listener use in one TypeScript module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse.
pub fn TypeScript(
	Text:&str,

	Path:&str,

	Events:&[Event::Struct],
) -> Result<Vec<Listen::Struct>, Vec<String>> {
	use crate::Derive::Editor::Parse;

	Parse::Fn(Text, Path, TypeScriptExtractor { Events, File:Path })
}

/// The one selection pass over a parsed TypeScript module.
struct TypeScriptExtractor<'a> {
	/// The event table that resolves a `SkyEvent.<Variant>` reference.
	Events:&'a [Event::Struct],

	/// The repository-relative file the uses were read from.
	File:&'a str,
}

impl crate::Derive::Editor::Parse::Visit<Vec<Listen::Struct>>
	for TypeScriptExtractor<'_>
{
	fn Fn(
		&self,

		Program:&oxc_ast::ast::Program<'_>,
	) -> Result<Vec<Listen::Struct>, Vec<String>> {
		let mut Collector = TypeScriptCollector {
			Events:self.Events,

			File:self.File,

			Found:Vec::new(),
		};

		oxc_ast_visit::Visit::visit_program(&mut Collector, Program);

		Ok(Collector.Found)
	}
}

/// The OXC visitor that collects listener uses.
struct TypeScriptCollector<'a> {
	/// The event table that resolves a `SkyEvent.<Variant>` reference.
	Events:&'a [Event::Struct],

	/// The repository-relative file the uses were read from.
	File:&'a str,

	/// The listener uses found, in source order.
	Found:Vec<Listen::Struct>,
}

impl<'a> oxc_ast_visit::Visit<'a> for TypeScriptCollector<'a> {
	/// Record a `listen`/`Register` call with a `sky://` string literal.
	fn visit_call_expression(
		&mut self,

		Node:&oxc_ast::ast::CallExpression<'a>,
	) {
		if let Some(Name) = CallName(&Node.callee) {
			if Name == "listen" || Name == "Register" {
				if let Some(Wire) = FirstArgument(&Node.arguments) {
					if Wire.starts_with("sky://") {
						self.Found.push(Listen::Struct {
							File:self.File.to_string(),

							Name:Wire,
						});
					}
				}
			}
		}

		oxc_ast_visit::walk::walk_call_expression(self, Node);
	}

	/// Record a `SkyEvent.<Variant>` member resolved through the table.
	fn visit_static_member_expression(
		&mut self,

		Node:&oxc_ast::ast::StaticMemberExpression<'a>,
	) {
		if let oxc_ast::ast::Expression::Identifier(Object) = &Node.object {
			if Object.name.as_str() == "SkyEvent" {
				if let Some(Each) = self
					.Events
					.iter()
					.find(|Each| Each.Variant == Node.property.name.as_str())
				{
					self.Found.push(Listen::Struct {
						File:self.File.to_string(),

						Name:Each.Wire.clone(),
					});
				}
			}
		}

		oxc_ast_visit::walk::walk_static_member_expression(self, Node);
	}
}

/// The identifier a call's callee names, when it names one.
fn CallName(Callee:&oxc_ast::ast::Expression<'_>) -> Option<String> {
	match Callee {
		oxc_ast::ast::Expression::Identifier(Value) => {
			Some(Value.name.as_str().to_string())
		},

		oxc_ast::ast::Expression::StaticMemberExpression(Value) => {
			Some(Value.property.name.as_str().to_string())
		},

		_ => None,
	}
}

/// The first argument as a string, when it is a string literal.
fn FirstArgument(Arguments:&[oxc_ast::ast::Argument<'_>]) -> Option<String> {
	match Arguments.first() {
		Some(oxc_ast::ast::Argument::StringLiteral(Value)) => {
			Value.value.as_str().map(|Each| Each.to_string())
		},

		_ => None,
	}
}

/// Fold the emitter and listener rows into one row per channel.
pub fn Join(
	Emits:&[Emit::Struct],

	Listens:&[Listen::Struct],
) -> Vec<Channel::Struct> {
	let mut Found:BBTreeMap<String, Channel::Struct> = BBTreeMap::new();

	for Each in Emits {
		Found
			.entry(Each.Name.clone())
			.or_insert_with(|| {
				Channel::Struct {
					EmittedFrom:Vec::new(),

					ListenedFromSky:false,

					Name:Each.Name.clone(),
				}
			})
			.EmittedFrom
			.push(Each.File.clone());
	}

	for Each in Listens {
		Found
			.entry(Each.Name.clone())
			.or_insert_with(|| {
				Channel::Struct {
					EmittedFrom:Vec::new(),

					ListenedFromSky:false,

					Name:Each.Name.clone(),
				}
			})
			.ListenedFromSky = true;
	}

	Found.into_values().collect()
}
