//! # Codegen::Sync::SkyChannel: the Sky channel mirror from Derive::SkyChannel
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Output>`: read the `DefineSkyEvents!` table
//!   for the variant-to-wire map, scan the Mountain and Vine Rust call sites
//!   through `Derive::SkyChannel::Extract::Rust` with that table plus the
//!   `SendUserInterfaceRequest` helper scan (`RequestEmits`), scan the Sky
//!   TypeScript uses through `Derive::SkyChannel::Extract::TypeScript`, read
//!   each Rust file's `...::<Module>::Fn` helper references through
//!   `Derive::SkyChannel::Extract::Helpers` and resolve them against the
//!   scanned files' module paths through `Derive::SkyChannel::Extract::Resolve`
//!   so a live dispatcher caller is recorded in `EmittedFrom`, join them with
//!   `Derive::SkyChannel::Extract::Join`, and render `SkyChannels.ts`.
//!   `Extract::Rust` narrows a `format!("sky://...")` literal prefix (directly
//!   or through a local binding) to the suffix literals named in the module
//!   when any match a table wire, otherwise to every table wire that starts
//!   with it, resolves module-level `const` channels and `match` expressions
//!   whose arms name `sky://` wires, reads
//!   `SendNotification::Fn`/`RelayToSky::Fn` channel arguments, reads an
//!   `Emit*` helper's argument-1 channel (`EmitSky(handle, channel, payload)`)
//!   when argument 0 does not resolve, and resolves a `LogSkyEmit` channel
//!   bound by destructuring a tuple-returning helper in the same module (`let
//!   (Channel, Payload) = AlreadyOpenEvent(uri)`); `Join` lists each emitting
//!   file once per channel. A `//! ## Legacy` module contributes no rows, and a
//!   module-level `const EVENT` wire (a VSCodeAPI relay tile) contributes one
//!   row for that file.
//! - `Warn(Found:&[Channel::Struct])`: print every channel with an emitter and
//!   no listener, or a listener and no emitter, without dropping it.
//! - `MUST` every channel name come from parsed syntax or the event table,
//!   never from a regex over the file text (mechanism: the extract calls and
//!   `RequestEmits`'s `syn` parse).
//! - `MUST` render through the sibling `SkyChannels.ts` skeleton and the
//!   TypeScript `Syntactic::TypeScript::Machine`: the `SkyChannels` rows are
//!   composed as a `Model::Value::Array` wrapped in `AsConst`, the count as a
//!   `Model::Value::Number`, and both are patched at their OXC spans
//!   (mechanism: one `Machine::Run` call). `SkyChannelName` derives from the
//!   rendered rows (`(typeof SkyChannels)[number]["Name"]`) instead of a second
//!   generated union.
//! - `MUST` fail on an unreadable file (mechanism: `Read::Fn`).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - Does not prove a call site runs in the selected entry; a syntactic use is
//!   the evidence it records.
//! - `RequestEmits` resolves the `SendUserInterfaceRequest` channel argument
//!   only when it is a literal, a `SkyEvent::Enum::<Variant>.AsStr()` path or a
//!   local `let` binding to one of those; a parameter passed through another
//!   wrapper is invisible.
//! - A tuple-returning helper is resolved only when it is defined in the same
//!   module and its tuple is the block's last expression; a helper imported
//!   from another module or returning a named struct is invisible.
//! - A dynamically formatted channel is narrowed to the suffix literals named
//!   in the module (doc comments included) when any match a `SkyEvent` wire; a
//!   module with no matching suffix literal falls back to every `SkyEvent` wire
//!   sharing the literal prefix. A suffix supplied only by a caller is not
//!   recovered, so the prefix can over- or under-approximate the concrete
//!   channel.
//! - A helper reference resolves only when at least two module path segments
//!   suffix-match a scanned emitting file's path (after
//!   `Configuration/Source/`, without `.rs`, with `::` separators), longest
//!   suffix first; a reference through an alias, a shorter path, a module
//!   outside the scanned tree or a module whose only emits are legacy is
//!   invisible, while a function-pointer table entry or a path that never
//!   executes still counts as a caller.
//! - Does not validate the TypeScript beyond `Codegen::Table::Validate`.
//!
//! Because: both sides of a channel are derived from their own syntax, so the
//! build can render the mirror without a human running a generator.

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use Syntactic::TypeScript::{Machine, Model::Value};

use crate::{
	Derive::{
		Channel::Project::Event,
		SkyChannel::Project::{Channel, Emit, Listen},
	},
	Runtime::Error::{Enum, Result::Type},
};

/// The Mountain source tree the channel scan reads.
const Mountain:&str = "Element/Mountain/Configuration/Source";

/// The Vine source tree the channel scan reads.
const Vine:&str = "Element/Vine/Configuration/Source";

/// The Sky source tree the channel scan reads.
const Sky:&str = "Element/Sky/Source";

/// The generated Sky channel mirror.
const Destination:&str = "Element/Sky/Source/Function/Generated/SkyChannels.ts";

/// Tracks the TypeScript template so cargo rebuilds when it changes.
const _Template_Source:&str = include_str!("SkyChannels.ts");

/// Compiled `SkyChannels.ts` template (Rest, build time).
const Template:&str =
	Compile::Template!("Configuration/Source/Codegen/Sync/SkyChannels.ts");

/// The rendered mirror and the channel rows the warning pass prints.
pub struct Output {
	/// The rendered `SkyChannels.ts` artefact.
	pub Plan:super::Artefact,

	/// The joined channel rows, in wire-name order.
	pub Channels:Vec<Channel::Struct>,
}

/// Render the Sky channel mirror and return the channel rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a source cannot be read or parsed, the event
/// table is empty, or the rendered TypeScript does not parse.
pub fn Fn(LandRoot:&Path) -> Type<Output> {
	// The listener scan matches the TypeScript property the code writes, so
	// resolve `SkyEvent.<Variant>` through the mirror's spelling; the Rust
	// scan resolves `SkyEvent::Enum::<Variant>` through the raw variant names.
	let Spelled = super::SkyEvent::Spelled(LandRoot)?;

	let Raw = super::SkyEvent::Raw(LandRoot)?;

	let MountainPaths = {
		let mut Paths = super::Walk::Fn(&LandRoot.join(Mountain));

		Paths.extend(super::Walk::Fn(&LandRoot.join(Vine)));

		Paths
	};

	// Each file is read and scanned on the pool; the per-file captures are
	// merged below in walk order, so each channel's emitter list keeps the
	// order the sequential scan produced.
	let MountainFound:Vec<(
		Vec<Emit::Struct>,
		Vec<crate::Derive::SkyChannel::Extract::Helper>,
	)> = crate::Runtime::Pool::Fn(
		&MountainPaths,
		|At:&PathBuf| -> Type<(
			Vec<Emit::Struct>,
			Vec<crate::Derive::SkyChannel::Extract::Helper>,
		)> {
			if !matches!(
				Eliminate::Language::Of(At),
				Some(Eliminate::Language::Enum::Rust)
			) {
				return Ok((Vec::new(), Vec::new()));
			}

			let Text = super::Read::Fn(At)?;

			let Relative = super::Relative::Fn(LandRoot, At);

			let mut Emits = crate::Derive::SkyChannel::Extract::Rust(
				&Text, &Relative, &Raw,
			)
			.map_err(|Each| Enum::Manifest(Each.join("; ")))?;

			// `SendUserInterfaceRequest(Environment, EventName, Payload)` is
			// Mountain's shared request/reply emitter; its channel argument is
			// not named like an `Emit*` call, so record those sites here.
			Emits.extend(
				RequestEmits(&Text, &Relative, &Raw)
					.map_err(|Each| Enum::Manifest(Each))?,
			);

			let Helpers =
				crate::Derive::SkyChannel::Extract::Helpers(&Text, &Relative)
					.map_err(|Each| Enum::Manifest(Each.join("; ")))?;

			Ok((Emits, Helpers))
		},
	)?;

	let SkyPaths = super::Walk::Fn(&LandRoot.join(Sky));

	let SkyFound:Vec<Vec<Listen::Struct>> = crate::Runtime::Pool::Fn(
		&SkyPaths,
		move |At:&PathBuf| -> Type<Vec<Listen::Struct>> {
			match At.extension().and_then(|Each| Each.to_str()) {
				Some("ts") | Some("tsx") => {},

				_ => return Ok(Vec::new()),
			}

			crate::Derive::SkyChannel::Extract::TypeScript(
				&super::Read::Fn(At)?,
				&super::Relative::Fn(LandRoot, At),
				&Spelled,
			)
			.map_err(|Each| Enum::Manifest(Each.join("; ")))
		},
	)?;

	let Emits:Vec<Emit::Struct> =
		MountainFound.iter().flat_map(|(Each, _)| Each.clone()).collect();

	let Helpers:Vec<crate::Derive::SkyChannel::Extract::Helper> =
		MountainFound.into_iter().flat_map(|(_, Each)| Each).collect();

	let Emits = crate::Derive::SkyChannel::Extract::Resolve(&Emits, &Helpers);

	let Listens:Vec<Listen::Struct> = SkyFound.into_iter().flatten().collect();

	let Channels = crate::Derive::SkyChannel::Extract::Join(&Emits, &Listens);

	let Rendered = Render(&Channels)?;

	Ok(Output {
		Plan:super::Artefact { Path:LandRoot.join(Destination), Text:Rendered },

		Channels,
	})
}

/// Read `SendUserInterfaceRequest` call sites in one Rust module whose second
/// argument resolves to a `sky://` wire.
///
/// # Errors
///
/// Returns a `Path`-prefixed message when `Text` does not parse.
fn RequestEmits(
	Text:&str,

	Path:&str,

	Events:&[Event::Struct],
) -> Result<Vec<Emit::Struct>, String> {
	if crate::Derive::SkyChannel::Extract::Legacy(Text) {
		return Ok(Vec::new());
	}

	let Source =
		syn::parse_file(Text).map_err(|Each| format!("{Path}: {Each}"))?;

	let mut Collector = RequestCollector {
		File:Path.to_string(),

		Found:Vec::new(),

		Events,

		Scopes:Vec::new(),
	};

	syn::visit::Visit::visit_file(&mut Collector, &Source);

	Ok(Collector.Found)
}

/// The one selection pass over a parsed Rust module for
/// `SendUserInterfaceRequest` call sites.
struct RequestCollector<'a> {
	/// The repository-relative file the call sites were read from.
	File:String,

	/// The emit call sites found, in source order.
	Found:Vec<Emit::Struct>,

	/// The event table that resolves a `SkyEvent::Enum::<Variant>` argument.
	Events:&'a [Event::Struct],

	/// The local `let` bindings per open block that hold a resolved wire.
	Scopes:Vec<BBTreeMap<String, String>>,
}

impl<'ast, 'a> syn::visit::Visit<'ast> for RequestCollector<'a> {
	/// Record a `SendUserInterfaceRequest` call (channel is argument 1).
	fn visit_expr_call(&mut self, Node:&'ast syn::ExprCall) {
		if let syn::Expr::Path(Value) = &*Node.func {
			if Value
				.path
				.segments
				.last()
				.map(|Each| {
					Each.ident.to_string() == "SendUserInterfaceRequest"
				})
				.unwrap_or(false)
			{
				self.Record(&Node.args, 1);
			}
		}

		syn::visit::visit_expr_call(self, Node);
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
	/// syntax tree cannot see (`effect!(run_time, { ... })`).
	fn visit_expr_macro(&mut self, Node:&'ast syn::ExprMacro) {
		RequestMacroTokens(
			&Node.mac.tokens,
			&self.File,
			self.Events,
			&mut self.Found,
		);

		syn::visit::visit_expr_macro(self, Node);
	}

	/// Descend into a statement-position macro's token stream.
	fn visit_stmt_macro(&mut self, Node:&'ast syn::StmtMacro) {
		RequestMacroTokens(
			&Node.mac.tokens,
			&self.File,
			self.Events,
			&mut self.Found,
		);

		syn::visit::visit_stmt_macro(self, Node);
	}

	/// Descend into an item-position macro's token stream.
	fn visit_item_macro(&mut self, Node:&'ast syn::ItemMacro) {
		RequestMacroTokens(
			&Node.mac.tokens,
			&self.File,
			self.Events,
			&mut self.Found,
		);

		syn::visit::visit_item_macro(self, Node);
	}
}

/// Descend into the groups of a macro token stream for `RequestCollector`.
fn RequestMacroTokens(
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

		if RequestVisitGroup(&Stream, File, Events, Found) {
			continue;
		}

		RequestMacroTokens(&Stream, File, Events, Found);
	}
}

/// Visit one macro group's tokens as a block or a match-arm list; whether it
/// parsed.
fn RequestVisitGroup(
	Stream:&proc_macro2::TokenStream,

	File:&str,

	Events:&[Event::Struct],

	Found:&mut Vec<Emit::Struct>,
) -> bool {
	if let Ok(Block) = syn::parse2::<syn::Block>(quote::quote! { { #Stream } })
	{
		let mut Collector = RequestCollector {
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
		let mut Collector = RequestCollector {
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

impl RequestCollector<'_> {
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

/// Render the Sky channel mirror as TypeScript.
fn Render(Found:&[Channel::Struct]) -> Type<String> {
	let Rows:Vec<Value> = Found
		.iter()
		.map(|Each| {
			Value::Object(vec![
				("Name".to_string(), Value::String(Each.Name.clone())),
				(
					"EmittedFrom".to_string(),
					Value::Array(
						Each.EmittedFrom
							.iter()
							.map(|Path| Value::String(Path.clone()))
							.collect(),
					),
				),
				(
					"ListenedFromSky".to_string(),
					Value::Bool(Each.ListenedFromSky),
				),
			])
		})
		.collect();

	let Patches:[(String, Value); 2] = [
		(
			"SkyChannels".to_string(),
			Value::AsConst(Box::new(Value::Array(Rows))),
		),
		("SkyChannelCount".to_string(), Value::Number(Found.len() as f64)),
	];

	let Rendered = Machine::Run(Template, &Patches)
		.map_err(|Each| Enum::Manifest(format!("SkyChannels: {Each}")))?;

	super::super::Table::Validate("SkyChannels", &Rendered)
}

/// Print the channels one side uses without the other.
pub fn Warn(Found:&[Channel::Struct]) {
	let EmitterOnly:Vec<&Channel::Struct> = Found
		.iter()
		.filter(|Each| !Each.EmittedFrom.is_empty() && !Each.ListenedFromSky)
		.collect();

	let ListenerOnly:Vec<&Channel::Struct> = Found
		.iter()
		.filter(|Each| Each.EmittedFrom.is_empty() && Each.ListenedFromSky)
		.collect();

	if !EmitterOnly.is_empty() {
		println!(
			"codegen\twarn\t{} sky:// channels have emitters but no Sky \
			 listener:",
			EmitterOnly.len()
		);

		for Each in EmitterOnly {
			println!(
				"  - {} (emitted from {} site(s))",
				Each.Name,
				Each.EmittedFrom.len()
			);
		}
	}

	if !ListenerOnly.is_empty() {
		println!(
			concat!(
				"codegen\twarn\t{} sky:// channels have Sky listeners ",
				"but no Mountain emitter:"
			),
			ListenerOnly.len()
		);

		for Each in ListenerOnly {
			println!("  - {}", Each.Name);
		}
	}
}
