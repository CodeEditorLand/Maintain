//! # Derive::SkyChannel::Extract: channel call sites read from syntax
//!
//! ## Contract
//!
//! - `Rust(Text:&str, Path:&str, Events:&[Event::Struct]) ->
//!   Result<Vec<Emit::Struct>, Vec<String>>`: parses one Rust module and
//!   returns every call whose callee is `Emit*`/`emit`/`emit_str` (channel is
//!   the first argument), `emit_to` (the target is the first argument and the
//!   channel is the second argument), `LogSkyEmit` (channel is the second
//!   argument) or `SendNotification::Fn`/`RelayToSky::Fn` (channel is the
//!   second argument), an `Emit*` helper whose first argument does not resolve
//!   to a wire and whose second argument does (the `EmitSky(handle, channel,
//!   payload)` shape), or a `LogSkyEmit` whose channel is a tuple-destructured
//!   binding (`let (Channel, Payload) = Helper(...)` where `Helper` is a
//!   function in the same module returning a tuple whose first element
//!   resolves, or an `Option`/`Result` of that tuple through `Some`/`Ok`,
//!   `match`, block or `?`), whose channel resolves to a `sky://` wire: a
//!   string literal, a `SkyEvent::Enum::<Variant>.AsStr()` path resolved
//!   through `Events` (optionally wrapped in `.to_string()`/`.to_owned()`), a
//!   local `let` binding or a module-level `const` to one of those, a local
//!   function's tuple first element (or the first element of a tuple
//!   expression), a `match` expression whose every arm resolves to a `sky://`
//!   wire (each arm's wire is recorded), or a `format!` whose template starts
//!   with `sky://` and whose literal prefix before the first `{` matches one or
//!   more `Events` wires (each matching wire is recorded, narrowed to the
//!   suffix literals named in the module when any match), in source order.
//! - `Rust` ignores a module whose leading doc header carries `//! ## Legacy`
//!   (an unreachable legacy handler is not provenance) and records a
//!   module-level `const EVENT` whose initializer resolves to a `sky://` wire
//!   as one emit row for that file.
//! - `Rust` narrows a `format!` channel prefix to the suffix literals named in
//!   the same module (doc comments included) when at least one names an
//!   `Events` wire suffix, and otherwise falls back to every `Events` wire
//!   sharing the prefix.
//! - `Legacy(Text:&str) -> bool` reports whether a module's leading doc header
//!   carries `//! ## Legacy`; `Rust`, `Helpers` and the generator's
//!   `SendUserInterfaceRequest` scan use it to exclude legacy modules.
//! - `Helpers(Text:&str, Path:&str) -> Result<Vec<Helper>, Vec<String>>`:
//!   parses one Rust module and returns every `...::<Module>::Fn` path
//!   reference with at least two module segments (a call callee or a
//!   function-pointer table entry), in source order; it descends into macro
//!   token groups whose tokens parse as a block or match arms the same way
//!   `Rust` does.
//! - `Resolve(Emits:&[Emit::Struct], Helpers:&[Helper]) -> Vec<Emit::Struct>`:
//!   adds one emit row per helper reference whose module path suffix (at least
//!   two segments, longest suffix first) matches the module path of a scanned
//!   file that emits a wire, so the live caller file is recorded in
//!   `EmittedFrom`.
//! - `TypeScript(Text:&str, Path:&str, Events:&[Event::Struct]) ->
//!   Result<Vec<Listen::Struct>, Vec<String>>`: parses one TypeScript module
//!   and returns every `listen`/`Register` call with a `sky://` string literal
//!   plus every `SkyEvent.<Variant>` member resolved through `Events`, in
//!   source order.
//! - `Join(Emits:&[Emit::Struct], Listens:&[Listen::Struct]) ->
//!   Vec<Channel::Struct>`: folds both sides into one row per channel, in
//!   wire-name order (`BBTreeMap`), keeping the emitter files in input order
//!   and listing each emitting file once.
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
//! - `Rust` accepts a method call (`self.emit(...)`, `handle.emit_to(...)`) and
//!   a free/path call (`Host.EmitToRenderer(...)`), not a call whose argument
//!   is a parameter passed into the function; `emit_to` is read with its target
//!   at index 0 and its channel at index 1 (a UFCS `Emitter::emit_to(&handle,
//!   target, channel, payload)` call has its channel at index 2), and
//!   `LogSkyEmit`, `SendNotification::Fn` and `RelayToSky::Fn` are the other
//!   wrappers whose channel argument is read.
//! - `Rust` reads only the literal text before the first `{` of a `format!`
//!   template; it does not evaluate the arguments, so a suffix that picks one
//!   concrete event records every `Events` wire sharing the prefix, and a
//!   template whose prefix is exactly `sky://` is ignored.
//! - `Rust` resolves `SkyEvent::Enum::<Variant>` only when `Events` carries the
//!   variant; an unknown variant yields no emit row rather than a guess.
//! - `Rust` resolves an `Emit*` helper's channel at argument index 1 only when
//!   argument index 0 does not resolve to a `sky://` wire; a helper whose
//!   channel sits at a later index, or whose arguments are reordered, is
//!   invisible.
//! - `Rust` resolves a tuple-returning helper only when it is defined in the
//!   same module, returns a tuple as the block's last expression, and its first
//!   element is one of the forms above; a helper in another module or one that
//!   returns a named struct or binds the tuple before returning is invisible.
//! - `Rust` narrows a `format!` suffix only from string literals in the same
//!   module; a suffix supplied only by a caller or built at run time is not
//!   recovered (the fallback covers a module with no matching suffix literal),
//!   and a suffix literal named only in a doc comment counts as a candidate.
//! - `Rust` tracks a local `let` binding only inside the block that declares
//!   it, and does not follow a rebinding or a mutation. A `const` is resolved
//!   by its initializer across the whole file, but only when that initializer
//!   itself resolves to a literal, an event-table variant, a `format!` template
//!   or another resolvable `const`; a `const` built by a call or a macro other
//!   than `format!` is invisible. A `match` expression is resolved only when
//!   every arm's body resolves to a `sky://` target; an arm with a guard, a
//!   block or a non-`sky://` body is skipped, so a match mixing sky and non-sky
//!   arms records only the sky arms.
//! - `Rust` descends into macro token groups whose tokens parse as a block or
//!   as match arms (`Compositional::Trigger!`, `Compositional::Lookup!`,
//!   `effect!`); a group whose DSL tokens parse as neither is descended token
//!   by token and its non-Rust tokens are skipped, so a call written in a
//!   wholly non-Rust macro grammar can still be missed.
//! - `TypeScript` resolves `SkyEvent.<Variant>` only when `Events` carries the
//!   variant; an unknown variant yields no listener row rather than a guess.
//! - `TypeScript` does not follow aliases (`const E = SkyEvent`) or computed
//!   member access (`SkyEvent[Name]`).
//! - `Helpers` resolves a `::Fn` reference only against the scanned files'
//!   module paths (the path after `Configuration/Source/`, without `.rs`, with
//!   `::` separators); a reference with fewer than two module segments, to a
//!   module outside the scanned tree or to a module with no emit is invisible.
//!   `Resolve` treats every matching path reference as a possible call,
//!   including a function-pointer table entry or a path that never executes; it
//!   does not evaluate conditions or call graphs.
//! - `Join` does not prove a listener is installed; a syntactic use is the
//!   evidence it records.
//!
//! Cohesive mechanism: the two visitors, `MacroTokens` and `Join` are one
//! derivation of the channel set from its call sites; the private `Emitter`,
//! `Notify`, `Target`, `Resolve`, `Format`, `Visit_Group`, `CallName`,
//! `FirstArgument` and `Event` helpers serve those passes alone.
//! `Collect_Tuples` resolves the tuple-returning helper bindings
//! `Resolve_Expression` reads; `Helpers`, `HelperMacroTokens`, `Resolve`,
//! `Module_Key` and `Common_Suffix` read and resolve live helper callers.

use bbtree::unsync::BBTreeMap;

use crate::Derive::Channel::Project::Event;
use super::Project::{Channel, Emit, Listen};

/// Whether one Rust module's leading doc header marks it legacy.
pub fn Legacy(Text:&str) -> bool {
	Text.lines().take(32).any(|Each| Each.trim() == "//! ## Legacy")
}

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
	// Legacy unreachable handlers are retained as reference only; they are not
	// live provenance for a channel.
	if Legacy(Text) {
		return Ok(Vec::new());
	}

	let Source = M!(Take_Ok(syn::parse_file(Text), Each, Each, {
		return Err(vec![format!("{Path}: {Each}")]);
	}));

	let Consts = Collect_Consts(&Source, Events);

	let Tuples = Collect_Tuples(&Source, Events, &Consts);

	let Suffixes = Collect_Suffixes(&Source, Events);

	let mut Collector = RustCollector {
		File:Path.to_string(),

		Found:Vec::new(),

		Events,

		Consts:&Consts,

		Tuples:&Tuples,

		Suffixes:&Suffixes,

		Scopes:Vec::new(),
	};

	// A VSCodeAPI tile names its relay event in a module-level `EVENT` const;
	// that declaration is the live caller's provenance even though the actual
	// emit happens in the relay layer.
	if let Some(Target::Wire(Wire)) = Consts.get("EVENT") {
		if Wire.starts_with("sky://") {
			Collector.Found.push(Emit::Struct {
				File:Path.to_string(),

				Name:Wire.clone(),
			});
		}
	}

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

	/// The module-level `const` bindings that hold a resolved wire, a
	/// `format!` prefix or a union of them.
	Consts:&'a BBTreeMap<String, Target>,

	/// The module-level function bindings whose last expression resolves to a
	/// wire (`AlreadyOpenEvent`, `Webview::Event_Of` and their kind).
	Tuples:&'a BBTreeMap<String, Target>,

	/// The suffix literals named in this module, used to narrow a dynamic
	/// `format!` channel prefix to the wires it can actually complete.
	Suffixes:&'a [String],

	/// The local `let` bindings per open block that hold a resolved wire or
	/// a `format!` prefix.
	Scopes:Vec<BBTreeMap<String, Target>>,
}

/// A channel target an expression resolves to.
#[derive(Clone)]
enum Target {
	/// One concrete `sky://` wire.
	Wire(String),

	/// The literal prefix of a `format!` channel, completed at run time.
	Prefix(String),

	/// Every concrete target a `match` expression's arms resolve to.
	Many(Vec<Target>),
}

impl Target {
	/// Whether the target can name a `sky://` channel.
	fn Sky(&self) -> bool {
		match self {
			Target::Wire(Wire) => Wire.starts_with("sky://"),

			Target::Prefix(Prefix) => {
				Prefix.starts_with("sky://") && Prefix.len() > "sky://".len()
			},

			Target::Many(Each) => Each.iter().any(Target::Sky),
		}
	}
}

/// The module-level `const` bindings in one parsed file that resolve to a
/// `sky://` target, resolved to a fixed point so one `const` may name another.
fn Collect_Consts(
	Source:&syn::File,

	Events:&[Event::Struct],
) -> BBTreeMap<String, Target> {
	struct RawCollector {
		/// Every `const` name and initializer, in source order.
		Raw:Vec<(String, syn::Expr)>,
	}

	impl<'ast> syn::visit::Visit<'ast> for RawCollector {
		/// Remember one `const` item's name and initializer.
		fn visit_item_const(&mut self, Node:&'ast syn::ItemConst) {
			self.Raw.push((Node.ident.to_string(), (*Node.expr).clone()));

			syn::visit::visit_item_const(self, Node);
		}
	}

	let mut Raw = RawCollector { Raw:Vec::new() };

	syn::visit::Visit::visit_file(&mut Raw, Source);

	let mut Consts:BBTreeMap<String, Target> = BBTreeMap::new();

	let NoScopes:Vec<BBTreeMap<String, Target>> = Vec::new();

	let NoTuples:BBTreeMap<String, Target> = BBTreeMap::new();

	for _ in 0..Raw.Raw.len() {
		let mut Progress = false;

		for (Name, Expression) in &Raw.Raw {
			if Consts.contains_key(Name) {
				continue;
			}

			if let Some(Target) = Resolve_Expression(
				Expression, &NoScopes, &Consts, &NoTuples, Events,
			) {
				if Target.Sky() {
					Consts.insert(Name.clone(), Target);

					Progress = true;
				}
			}
		}

		if !Progress {
			break;
		}
	}

	Consts
}

/// The module-level functions in one parsed file whose last expression resolves
/// to a `sky://` target, mapped to that target.
///
/// A tuple-returning helper (`fn AlreadyOpenEvent(uri) -> (&str, Value)`)
/// names the channel in its returned tuple, so a call to it resolves to the
/// first element; a `let (Channel, Payload) = Helper(...)` binding then
/// carries that target into `LogSkyEmit`. A helper returning
/// `Option<(&str, Value)>` with `Some((Const, ...))` match arms
/// (`Webview::Event_Of`) resolves the same way, including through `?`.
fn Collect_Tuples(
	Source:&syn::File,

	Events:&[Event::Struct],

	Consts:&BBTreeMap<String, Target>,
) -> BBTreeMap<String, Target> {
	struct RawCollector {
		/// Every function name and its last expression, in source order.
		Raw:Vec<(String, syn::Expr)>,
	}

	impl<'ast> syn::visit::Visit<'ast> for RawCollector {
		/// Remember one function's name and the expression its block ends with.
		fn visit_item_fn(&mut self, Node:&'ast syn::ItemFn) {
			if let Some(syn::Stmt::Expr(Expression, _)) =
				Node.block.stmts.last()
			{
				self.Raw.push((Node.sig.ident.to_string(), Expression.clone()));
			}

			syn::visit::visit_item_fn(self, Node);
		}
	}

	let mut Raw = RawCollector { Raw:Vec::new() };

	syn::visit::Visit::visit_file(&mut Raw, Source);

	let mut Tuples:BBTreeMap<String, Target> = BBTreeMap::new();

	let NoScopes:Vec<BBTreeMap<String, Target>> = Vec::new();

	let NoTuples:BBTreeMap<String, Target> = BBTreeMap::new();

	for (Name, Expression) in &Raw.Raw {
		if let Some(Target) =
			Resolve_Expression(Expression, &NoScopes, Consts, &NoTuples, Events)
		{
			if Target.Sky() {
				Tuples.insert(Name.clone(), Target);
			}
		}
	}

	Tuples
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
			} else if Name == "Fn" && Notify(&Node.func) {
				self.Record(&Node.args, 1);
			} else if Name == "emit_to" {
				self.Record(&Node.args, 2);
			} else if Emitter(&Name) {
				let Before = self.Found.len();

				self.Record(&Node.args, 0);

				if self.Found.len() == Before {
					// An `Emit*` helper taking the handle first and the
					// channel second (`EmitSky(handle, channel, payload)`).
					self.Record(&Node.args, 1);
				}
			}
		}

		syn::visit::visit_expr_call(self, Node);
	}

	/// Record a method call whose method is an emitter.
	fn visit_expr_method_call(&mut self, Node:&'ast syn::ExprMethodCall) {
		let Name = Node.method.to_string();

		if Name == "emit_to" {
			self.Record(&Node.args, 1);
		} else if Emitter(&Name) {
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

	/// Record a `let` binding whose initializer resolves to a `sky://` wire
	/// or a `format!` prefix.
	fn visit_local(&mut self, Node:&'ast syn::Local) {
		if let Some(Init) = &Node.init {
			let Name = match &Node.pat {
				syn::Pat::Ident(Ident) => Some(Ident.ident.to_string()),

				// A tuple binding (`let (Channel, Payload) = Helper(...)`)
				// names the channel first; the initializer resolves to the
				// helper's returned first element.
				syn::Pat::Tuple(Tuple) => {
					match Tuple.elems.first() {
						Some(syn::Pat::Ident(Ident)) => {
							Some(Ident.ident.to_string())
						},

						_ => None,
					}
				},

				_ => None,
			};

			if let Some(Name) = Name {
				if let Some(Wire) = self.Resolve(&Init.expr) {
					if Wire.Sky() {
						if let Some(Scope) = self.Scopes.last_mut() {
							Scope.insert(Name, Wire);
						}
					}
				}
			}
		}

		syn::visit::visit_local(self, Node);
	}

	/// Descend into an expression-position macro's token stream for Rust the
	/// syntax tree cannot see (macro DSLs such as `Compositional::Trigger!`).
	fn visit_expr_macro(&mut self, Node:&'ast syn::ExprMacro) {
		MacroTokens(
			&Node.mac.tokens,
			&self.File,
			self.Events,
			self.Consts,
			self.Tuples,
			self.Suffixes,
			&mut self.Found,
		);

		syn::visit::visit_expr_macro(self, Node);
	}

	/// Descend into a statement-position macro's token stream.
	fn visit_stmt_macro(&mut self, Node:&'ast syn::StmtMacro) {
		MacroTokens(
			&Node.mac.tokens,
			&self.File,
			self.Events,
			self.Consts,
			self.Tuples,
			self.Suffixes,
			&mut self.Found,
		);

		syn::visit::visit_stmt_macro(self, Node);
	}

	/// Descend into an item-position macro's token stream.
	fn visit_item_macro(&mut self, Node:&'ast syn::ItemMacro) {
		MacroTokens(
			&Node.mac.tokens,
			&self.File,
			self.Events,
			self.Consts,
			self.Tuples,
			self.Suffixes,
			&mut self.Found,
		);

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

	Consts:&BBTreeMap<String, Target>,

	Tuples:&BBTreeMap<String, Target>,

	Suffixes:&[String],

	Found:&mut Vec<Emit::Struct>,
) {
	for Tree in Tokens.clone() {
		let Group = match Tree {
			proc_macro2::TokenTree::Group(Value) => Value,

			_ => continue,
		};

		let Stream = Group.stream();

		if Visit_Group(&Stream, File, Events, Consts, Tuples, Suffixes, Found) {
			continue;
		}

		MacroTokens(&Stream, File, Events, Consts, Tuples, Suffixes, Found);
	}
}

/// Visit one group's tokens as a block or a match-arm list; whether it parsed.
fn Visit_Group(
	Stream:&proc_macro2::TokenStream,

	File:&str,

	Events:&[Event::Struct],

	Consts:&BBTreeMap<String, Target>,

	Tuples:&BBTreeMap<String, Target>,

	Suffixes:&[String],

	Found:&mut Vec<Emit::Struct>,
) -> bool {
	if let Ok(Block) = syn::parse2::<syn::Block>(quote::quote! { { #Stream } })
	{
		let mut Collector = RustCollector {
			File:File.to_string(),

			Found:std::mem::take(Found),

			Events,

			Consts,

			Tuples,

			Suffixes,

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

			Consts,

			Tuples,

			Suffixes,

			Scopes:Vec::new(),
		};

		syn::visit::Visit::visit_expr(&mut Collector, &Expression);

		*Found = Collector.Found;

		return true;
	}

	false
}

impl RustCollector<'_> {
	/// Record one call for every concrete `sky://` wire its argument at
	/// `Index` resolves to.
	fn Record(
		&mut self,

		Arguments:&syn::punctuated::Punctuated<syn::Expr, syn::Token![,]>,

		Index:usize,
	) {
		let Target = match Arguments
			.iter()
			.nth(Index)
			.and_then(|Each| self.Resolve(Each))
		{
			Some(Value) => Value,

			None => return,
		};

		for Wire in self.Expand(&Target) {
			self.Found.push(Emit::Struct { File:self.File.clone(), Name:Wire });
		}
	}

	/// The concrete `sky://` wires a target names; a `format!` prefix expands
	/// to every `Events` wire that starts with it.
	fn Expand(&self, Target:&Target) -> Vec<String> {
		match Target {
			Target::Wire(Wire) => {
				if Wire.starts_with("sky://") {
					vec![Wire.clone()]
				} else {
					Vec::new()
				}
			},

			Target::Prefix(Prefix) => {
				let mut Wires:Vec<String> = Vec::new();

				for Each in self
					.Events
					.iter()
					.filter(|Each| Each.Wire.starts_with(Prefix))
				{
					let Suffix = &Each.Wire[Prefix.len()..];

					if !self.Suffixes.is_empty()
						&& !self
							.Suffixes
							.iter()
							.any(|Candidate| Candidate.as_str() == Suffix)
					{
						continue;
					}

					if !Wires.contains(&Each.Wire) {
						Wires.push(Each.Wire.clone());
					}
				}

				Wires
			},

			Target::Many(Each) => {
				let mut Wires:Vec<String> = Vec::new();

				for Each in Each {
					for Wire in self.Expand(Each) {
						if !Wires.contains(&Wire) {
							Wires.push(Wire);
						}
					}
				}

				Wires
			},
		}
	}

	/// The channel target an expression resolves to, when it resolves.
	fn Resolve(&self, Expression:&syn::Expr) -> Option<Target> {
		Resolve_Expression(
			Expression,
			&self.Scopes,
			self.Consts,
			self.Tuples,
			self.Events,
		)
	}
}

/// The channel target an expression resolves to, when it resolves.
fn Resolve_Expression(
	Expression:&syn::Expr,

	Scopes:&[BBTreeMap<String, Target>],

	Consts:&BBTreeMap<String, Target>,

	Tuples:&BBTreeMap<String, Target>,

	Events:&[Event::Struct],
) -> Option<Target> {
	match Expression {
		syn::Expr::Lit(_) => {
			crate::Derive::Table::Str::Fn(Expression).map(Target::Wire)
		},

		syn::Expr::Paren(Value) => {
			Resolve_Expression(&Value.expr, Scopes, Consts, Tuples, Events)
		},

		syn::Expr::Reference(Value) => {
			Resolve_Expression(&Value.expr, Scopes, Consts, Tuples, Events)
		},

		syn::Expr::Block(Value) => {
			Value.block.stmts.last().and_then(|Each| {
				match Each {
					syn::Stmt::Expr(Expression, _) => {
						Resolve_Expression(
							Expression, Scopes, Consts, Tuples, Events,
						)
					},

					_ => None,
				}
			})
		},

		syn::Expr::Try(Value) => {
			Resolve_Expression(&Value.expr, Scopes, Consts, Tuples, Events)
		},

		syn::Expr::MethodCall(Value) => {
			match Value.method.to_string().as_str() {
				"AsStr" | "to_string" | "to_owned" => {
					Resolve_Expression(
						&Value.receiver,
						Scopes,
						Consts,
						Tuples,
						Events,
					)
				},

				_ => None,
			}
		},

		syn::Expr::Macro(Value) => Format_Expression(Value),

		syn::Expr::Tuple(Value) => {
			Value.elems.first().and_then(|Each| {
				Resolve_Expression(Each, Scopes, Consts, Tuples, Events)
			})
		},

		syn::Expr::Call(Value) => {
			let Name = match &*Value.func {
				syn::Expr::Path(Path) => {
					Path.path.segments.last().map(|Each| Each.ident.to_string())
				},

				_ => None,
			};

			match Name.as_deref() {
				Some("Some") | Some("Ok") => {
					Value.args.first().and_then(|Each| {
						Resolve_Expression(Each, Scopes, Consts, Tuples, Events)
					})
				},

				Some(Each) => Tuples.get(Each).cloned(),

				None => None,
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
				return Scopes
					.iter()
					.rev()
					.find_map(|Each| Each.get(&Segments[0]).cloned())
					.or_else(|| Consts.get(&Segments[0]).cloned());
			}

			if Segments.len() >= 2 && Segments[Segments.len() - 2] == "Enum" {
				let Variant = &Segments[Segments.len() - 1];

				return Events
					.iter()
					.find(|Each| &Each.Variant == Variant)
					.map(|Each| Target::Wire(Each.Wire.clone()));
			}

			None
		},

		syn::Expr::Match(Value) => {
			let mut Targets:Vec<Target> = Vec::new();

			for Arm in &Value.arms {
				if matches!(&Arm.pat, syn::Pat::Guard(_)) {
					continue;
				}

				let Some(Target) = Resolve_Expression(
					&Arm.body, Scopes, Consts, Tuples, Events,
				) else {
					continue;
				};

				if Target.Sky()
					&& !Targets.iter().any(|Each| Same(Each, &Target))
				{
					Targets.push(Target);
				}
			}

			match Targets.len() {
				0 => None,

				1 => Targets.into_iter().next(),

				_ => Some(Target::Many(Targets)),
			}
		},

		_ => None,
	}
}

/// Whether two targets name the same wire, prefix or arm set.
fn Same(Left:&Target, Right:&Target) -> bool {
	match (Left, Right) {
		(Target::Wire(Left), Target::Wire(Right)) => Left == Right,

		(Target::Prefix(Left), Target::Prefix(Right)) => Left == Right,

		(Target::Many(Left), Target::Many(Right)) => {
			Left.len() == Right.len()
				&& Left.iter().zip(Right).all(|(Left, Right)| Same(Left, Right))
		},

		_ => false,
	}
}

/// The channel target a `format!` macro names: its literal text before the
/// first placeholder, or the whole literal when there is none.
fn Format_Expression(Expression:&syn::ExprMacro) -> Option<Target> {
	if Expression.mac.path.segments.last()?.ident.to_string() != "format" {
		return None;
	}

	let Arguments = Expression
		.mac
		.parse_body_with(
			syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated,
		)
		.ok()?;

	let Template = Arguments.first().and_then(crate::Derive::Table::Str::Fn)?;

	if !Template.starts_with("sky://") {
		return None;
	}

	match Template.find('{') {
		Some(At) => {
			let Prefix = &Template[..At];

			if Prefix.len() <= "sky://".len() {
				return None;
			}

			Some(Target::Prefix(Prefix.to_string()))
		},

		None => Some(Target::Wire(Template)),
	}
}

/// The suffix literals named in one module, narrowed to strings that complete
/// at least one `Events` wire.
///
/// A dynamic `format!("sky://group/{}", ...)` cannot be resolved statically in
/// general; when the module names the suffixes it accepts (a match allowlist,
/// a doc contract or an explicit wire literal), expanding the prefix only to
/// those suffixes keeps an unreachable wire out of the emitter's provenance.
fn Collect_Suffixes(Source:&syn::File, Events:&[Event::Struct]) -> Vec<String> {
	struct LiteralCollector {
		/// Every string literal in the module, in source order.
		Raw:Vec<String>,
	}

	impl<'ast> syn::visit::Visit<'ast> for LiteralCollector {
		/// Remember one string literal (doc attributes included).
		fn visit_lit_str(&mut self, Node:&'ast syn::LitStr) {
			self.Raw.push(Node.value());

			syn::visit::visit_lit_str(self, Node);
		}
	}

	let mut Collector = LiteralCollector { Raw:Vec::new() };

	syn::visit::Visit::visit_file(&mut Collector, Source);

	let mut Suffixes:Vec<String> = Vec::new();

	for Text in &Collector.Raw {
		for Candidate in Suffix_Candidates(Text) {
			if Candidate.is_empty() || Suffixes.contains(&Candidate) {
				continue;
			}

			let Known = Events.iter().any(|Each| {
				Each.Wire
					.strip_prefix("sky://")
					.and_then(|Rest| Rest.split_once('/'))
					.map(|(_, Tail)| Tail == Candidate.as_str())
					.unwrap_or(false)
			});

			if Known {
				Suffixes.push(Candidate);
			}
		}
	}

	Suffixes
}

/// The suffix candidates one string literal can name: every word-like token
/// (prose and doc comments included) after a `sky://<group>/` prefix or after
/// its last `.`, `:` or `/` separator, plus its kebab-case spelling.
fn Suffix_Candidates(Text:&str) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	let mut Token = String::new();

	for Char in Text.chars() {
		if Char.is_ascii_alphanumeric()
			|| matches!(Char, '_' | '-' | '.' | '/' | ':')
		{
			Token.push(Char);
		} else if !Token.is_empty() {
			Add_Suffix_Token(&Token, &mut Out);

			Token.clear();
		}
	}

	if !Token.is_empty() {
		Add_Suffix_Token(&Token, &mut Out);
	}

	Out
}

/// Add the suffix one token names and its kebab-case spelling.
fn Add_Suffix_Token(Token:&str, Out:&mut Vec<String>) {
	let Raw = if let Some(Rest) = Token.strip_prefix("sky://") {
		Rest.split_once('/').map(|(_, Tail)| Tail).unwrap_or("")
	} else {
		match Token.rfind(|Char| Char == '.' || Char == ':' || Char == '/') {
			Some(At) => &Token[At + 1..],

			None => Token,
		}
	};

	if Raw.is_empty() {
		return;
	}

	if !Out.iter().any(|Each| Each.as_str() == Raw) {
		Out.push(Raw.to_string());
	}

	let Kebab = Kebab(Raw);

	if !Kebab.is_empty()
		&& Kebab != Raw
		&& !Out.iter().any(|Each| Each.as_str() == Kebab)
	{
		Out.push(Kebab);
	}
}

/// The kebab-case spelling of a camelCase suffix (`setHtml` -> `set-html`).
fn Kebab(Text:&str) -> String {
	let Chars:Vec<char> = Text.chars().collect();

	let mut Out = String::new();

	for (Index, Char) in Chars.iter().enumerate() {
		if Char.is_ascii_uppercase() {
			let Previous_Upper =
				Index > 0 && Chars[Index - 1].is_ascii_uppercase();

			let Next_Lower = Chars
				.get(Index + 1)
				.is_some_and(|Next| Next.is_ascii_lowercase());

			if Index > 0
				&& (!Previous_Upper || Next_Lower)
				&& !Out.ends_with('-')
			{
				Out.push('-');
			}

			Out.push(Char.to_ascii_lowercase());
		} else {
			Out.push(*Char);
		}
	}

	Out
}

/// Whether one callee expression is `SendNotification::Fn` or
/// `RelayToSky::Fn`, whose second argument is the channel.
fn Notify(Callee:&syn::Expr) -> bool {
	let Path = match Callee {
		syn::Expr::Path(Value) => &Value.path,

		_ => return false,
	};

	Path.segments.iter().any(|Each| {
		let Segment = Each.ident.to_string();

		Segment == "SendNotification" || Segment == "RelayToSky"
	})
}

/// Whether one callee identifier is an emitter call.
fn Emitter(Name:&str) -> bool {
	Name.starts_with("Emit")
		|| Name == "emit"
		|| Name == "emit_str"
		|| Name == "emit_to"
}

/// One `...::<Module>::Fn` path reference that may name an emitting helper.
pub struct Helper {
	/// The repository-relative file the reference was read from.
	pub File:String,

	/// The path segments before the final `Fn`.
	pub Path:Vec<String>,
}

/// Read every `...::<Module>::Fn` path reference in one Rust module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse.
pub fn Helpers(Text:&str, Path:&str) -> Result<Vec<Helper>, Vec<String>> {
	if Legacy(Text) {
		return Ok(Vec::new());
	}

	let Source = M!(Take_Ok(syn::parse_file(Text), Each, Each, {
		return Err(vec![format!("{Path}: {Each}")]);
	}));

	struct HelperCollector<'a> {
		/// The repository-relative file the references were read from.
		File:&'a str,

		/// The path references found, in source order.
		Found:Vec<Helper>,
	}

	impl<'ast, 'a> syn::visit::Visit<'ast> for HelperCollector<'a> {
		/// Remember one path whose last segment is `Fn` and whose prefix names
		/// at least two module segments.
		fn visit_expr_path(&mut self, Node:&'ast syn::ExprPath) {
			let Segments:Vec<String> = Node
				.path
				.segments
				.iter()
				.map(|Each| Each.ident.to_string())
				.collect();

			if Segments.len() >= 3 && Segments[Segments.len() - 1] == "Fn" {
				let Path = Segments[..Segments.len() - 1].to_vec();

				if !self
					.Found
					.iter()
					.any(|Each| Each.File == self.File && Each.Path == Path)
				{
					self.Found.push(Helper {
						File:self.File.to_string(),

						Path,
					});
				}
			}

			syn::visit::visit_expr_path(self, Node);
		}

		/// Descend into an expression-position macro's token stream for Rust
		/// the syntax tree cannot see (`effect!(run_time, { ... })`).
		fn visit_expr_macro(&mut self, Node:&'ast syn::ExprMacro) {
			HelperMacroTokens(&Node.mac.tokens, self.File, &mut self.Found);

			syn::visit::visit_expr_macro(self, Node);
		}

		/// Descend into a statement-position macro's token stream.
		fn visit_stmt_macro(&mut self, Node:&'ast syn::StmtMacro) {
			HelperMacroTokens(&Node.mac.tokens, self.File, &mut self.Found);

			syn::visit::visit_stmt_macro(self, Node);
		}

		/// Descend into an item-position macro's token stream.
		fn visit_item_macro(&mut self, Node:&'ast syn::ItemMacro) {
			HelperMacroTokens(&Node.mac.tokens, self.File, &mut self.Found);

			syn::visit::visit_item_macro(self, Node);
		}
	}

	/// Descend into the groups of a macro token stream, visiting any group
	/// whose tokens parse as Rust statements or as a match-arm list.
	fn HelperMacroTokens(
		Tokens:&proc_macro2::TokenStream,

		File:&str,

		Found:&mut Vec<Helper>,
	) {
		for Tree in Tokens.clone() {
			let Group = match Tree {
				proc_macro2::TokenTree::Group(Value) => Value,

				_ => continue,
			};

			let Stream = Group.stream();

			if HelperVisitGroup(&Stream, File, Found) {
				continue;
			}

			HelperMacroTokens(&Stream, File, Found);
		}
	}

	/// Visit one macro group's tokens as a block or a match-arm list; whether
	/// it parsed.
	fn HelperVisitGroup(
		Stream:&proc_macro2::TokenStream,

		File:&str,

		Found:&mut Vec<Helper>,
	) -> bool {
		if let Ok(Block) =
			syn::parse2::<syn::Block>(quote::quote! { { #Stream } })
		{
			let mut Collector =
				HelperCollector { File, Found:std::mem::take(Found) };

			syn::visit::Visit::visit_block(&mut Collector, &Block);

			*Found = Collector.Found;

			return true;
		}

		if let Ok(Expression) =
			syn::parse2::<syn::Expr>(quote::quote! { match __Land { #Stream } })
		{
			let mut Collector =
				HelperCollector { File, Found:std::mem::take(Found) };

			syn::visit::Visit::visit_expr(&mut Collector, &Expression);

			*Found = Collector.Found;

			return true;
		}

		false
	}

	let mut Collector = HelperCollector { File:Path, Found:Vec::new() };

	syn::visit::Visit::visit_file(&mut Collector, &Source);

	Ok(Collector.Found)
}

/// Add one emit row per helper reference whose module path suffix matches an
/// emitting file's module path.
pub fn Resolve(Emits:&[Emit::Struct], Helpers:&[Helper]) -> Vec<Emit::Struct> {
	let mut Files:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	for Each in Emits {
		if let Some(Key) = Module_Key(&Each.File) {
			let Entry = Files.entry(Key).or_default();

			if !Entry.contains(&Each.Name) {
				Entry.push(Each.Name.clone());
			}
		}
	}

	let mut Resolved:Vec<Emit::Struct> = Emits.to_vec();

	for Each in Helpers {
		let mut Best = 0usize;

		let mut Matched:Vec<&String> = Vec::new();

		for Key in Files.keys() {
			let Common = Common_Suffix(Key, &Each.Path);

			if Common < 2 {
				continue;
			}

			if Common > Best {
				Best = Common;

				Matched.clear();

				Matched.push(Key);
			} else if Common == Best {
				Matched.push(Key);
			}
		}

		for Key in Matched {
			if let Some(Wires) = Files.get(Key) {
				for Wire in Wires {
					Resolved.push(Emit::Struct {
						File:Each.File.clone(),

						Name:Wire.clone(),
					});
				}
			}
		}
	}

	Resolved
}

/// The module path a repository-relative source file names: the path after
/// `Configuration/Source/`, without `.rs`, with `::` separators.
fn Module_Key(File:&str) -> Option<String> {
	let Normalized = File.replace('\\', "/");

	let Relative = match Normalized.find("Configuration/Source/") {
		Some(At) => &Normalized[At + "Configuration/Source/".len()..],

		None => Normalized.as_str(),
	};

	let Stem = Relative.strip_suffix(".rs")?;

	Some(Stem.replace('/', "::"))
}

/// The number of trailing path segments two module paths share.
fn Common_Suffix(Key:&str, Path:&[String]) -> usize {
	let Key_Segments:Vec<&str> = Key.split("::").collect();

	let mut Common = 0usize;

	while Common < Key_Segments.len()
		&& Common < Path.len()
		&& Key_Segments[Key_Segments.len() - 1 - Common]
			== Path[Path.len() - 1 - Common].as_str()
	{
		Common += 1;
	}

	Common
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
		let Row = Found.entry(Each.Name.clone()).or_insert_with(|| {
			Channel::Struct {
				EmittedFrom:Vec::new(),

				ListenedFromSky:false,

				Name:Each.Name.clone(),
			}
		});

		if !Row.EmittedFrom.contains(&Each.File) {
			Row.EmittedFrom.push(Each.File.clone());
		}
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
