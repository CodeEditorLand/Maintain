//! # LibraryMaintain::Test::DispatchRoutes: dispatch arms read structurally
//!
//! ## Contract
//!
//! - `Extract`: parses `DispatchMatch.rs` with `syn`, descends the token groups
//!   of every `Compositional::Trigger!` and `Compositional::Lookup!` invocation
//!   (the same macro-token descent as `Derive::SkyChannel::Extract`), and
//!   records every `Store::Vocabulary::IPC::<Name>` path reference plus every
//!   string literal match-arm pattern in source order.
//! - `MUST` read the `Rows` literal arms of a `Compositional::Trigger!` table
//!   (for example `cocoon:notify`) even though they are not `syn::ExprMatch`
//!   nodes in the file's own syntax tree.
//! - `MUST` resolve every referenced `Store::Vocabulary::IPC` constant through
//!   `Substrate/Store/Source/Vocabulary.rs` to a wire string, and every wire
//!   MUST appear in `Common::IPC::Channel`'s `DefineChannels!` table or in a
//!   `HandlerRegistry.json` row (mechanism: syn parse of both tables and
//!   `serde_json` read of the registry; no text/regex scan of the dispatch
//!   arms).
//! - `MUST` report coverage: wires in the dispatch arms missing from
//!   `HandlerRegistry.json`, and registry wires absent from the dispatch arms.
//! - `MUST` see at least 100 distinct constants and 200 registry rows (guards
//!   against a vacuous pass).
//!
//! ## Limits
//!
//! - Only `Compositional::Trigger!`/`Lookup!` macro token groups are read;
//!   dispatch arms outside those macros are invisible.
//! - Prefix guards (`command.starts_with("terminal:")`) are not extracted as
//!   wires; only exact string-literal patterns are.
//! - Constants are resolved by name through the `IPC` module of
//!   `Vocabulary.rs`; an alias or computed wire is reported unresolved, never
//!   guessed.
//! - Reads the pinned Mountain, Common and Store siblings; a standalone
//!   checkout reports `NotEvaluated`, never agreement.
//!
//! Because: the route table is hand-authored Rust that the build derives facts
//! from; parsing it structurally proves every referenced vocabulary constant
//! names a real wire and measures its overlap with the generated handler
//! registry.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::{
	collections::{BTreeMap, BTreeSet},
	path::PathBuf,
};

use syn::{
	Expr,
	Item,
	Lit,
	Macro,
	Path,
	visit::{self, Visit},
};

/// What one dispatch parse found.
#[derive(Default)]
struct Extracted {
	/// Every `Store::Vocabulary::IPC::<Name>` reference, with occurrence
	/// count.
	Consts:BTreeMap<String, usize>,
	/// Every exact string-literal match-arm pattern, in source order.
	Literals:Vec<String>,
	/// Number of `Trigger!`/`Lookup!` macro invocations read.
	Macros:usize,
}

/// Visit one AST and collect paths and match-arm literal patterns.
struct Collector {
	Out:Extracted,
}

impl<'ast> Visit<'ast> for Collector {
	fn visit_macro(&mut self, Node:&'ast Macro) {
		let Segments = &Node.path.segments;

		if Segments
			.last()
			.map(|Each| Each.ident == "Trigger" || Each.ident == "Lookup")
			.unwrap_or(false)
			&& Segments
				.first()
				.map(|Each| Each.ident == "Compositional")
				.unwrap_or(false)
		{
			self.Out.Macros += 1;

			WalkTokens(&Node.tokens, &mut self.Out);
		}

		visit::visit_macro(self, Node);
	}

	fn visit_path(&mut self, Node:&'ast Path) {
		if let Some(Name) = VocabularyConstant(Node) {
			*self.Out.Consts.entry(Name).or_insert(0) += 1;
		}

		visit::visit_path(self, Node);
	}
}

/// The constant name when `Node` is `Store::Vocabulary::IPC::<Name>`.
fn VocabularyConstant(Node:&Path) -> Option<String> {
	let Segments:Vec<String> =
		Node.segments.iter().map(|Each| Each.ident.to_string()).collect();

	if Segments.len() < 4 {
		return None;
	}

	if Segments[0] != "Store"
		|| Segments[1] != "Vocabulary"
		|| Segments[2] != "IPC"
	{
		return None;
	}

	Some(Segments[3..].join("::"))
}

/// Descend macro token groups: parse a group as a block or as match arms and
/// visit the AST; otherwise recurse into its nested groups.
fn WalkTokens(Tokens:&proc_macro2::TokenStream, Out:&mut Extracted) {
	for Tree in Tokens.clone() {
		let Group = match Tree {
			proc_macro2::TokenTree::Group(Value) => Value,

			_ => continue,
		};

		let Stream = Group.stream();

		if let Ok(Block) =
			syn::parse2::<syn::Block>(quote::quote! { { #Stream } })
		{
			let mut Visitor = Collector { Out:std::mem::take(Out) };

			Visitor.visit_block(&Block);

			*Out = Visitor.Out;

			continue;
		}

		if let Ok(Expression) =
			syn::parse2::<Expr>(quote::quote! { match __Land { #Stream } })
		{
			// Top-level arms of this group are the route arms; nested matches
			// inside an arm body are not routes, so their literals are not
			// collected.
			if let Expr::Match(Match) = &Expression {
				for Arm in &Match.arms {
					LiteralTokens(
						&quote::ToTokens::to_token_stream(&Arm.pat),
						&mut Out.Literals,
					);
				}
			}

			let mut Visitor = Collector { Out:std::mem::take(Out) };

			Visitor.visit_expr(&Expression);

			*Out = Visitor.Out;

			continue;
		}

		WalkTokens(&Stream, Out);
	}
}

/// Collect string literal tokens anywhere inside a pattern token stream.
fn LiteralTokens(Tokens:&proc_macro2::TokenStream, Found:&mut Vec<String>) {
	for Tree in Tokens.clone() {
		match Tree {
			proc_macro2::TokenTree::Literal(Value) => {
				if let Ok(Lit::Str(Text)) =
					syn::parse2::<Lit>(proc_macro2::TokenStream::from(
						proc_macro2::TokenTree::Literal(Value),
					)) {
					Found.push(Text.value());
				}
			},

			proc_macro2::TokenTree::Group(Value) => {
				LiteralTokens(&Value.stream(), Found);
			},

			_ => {},
		}
	}
}

/// Read the `IPC` module's string constants from `Vocabulary.rs`.
fn Vocabulary(Text:&str) -> Result<BTreeMap<String, String>, String> {
	let File = syn::parse_file(Text).map_err(|Cause| Cause.to_string())?;

	let mut Map = BTreeMap::new();

	for Item in &File.items {
		let Item::Mod(Module) = Item else {
			continue;
		};

		if Module.ident != "IPC" {
			continue;
		}

		let Some((_, Items)) = &Module.content else {
			continue;
		};

		for Each in Items {
			let Item::Const(Constant) = Each else {
				continue;
			};

			let Expr::Lit(Literal) = &*Constant.expr else {
				continue;
			};

			let Lit::Str(Text) = &Literal.lit else {
				continue;
			};

			Map.insert(Constant.ident.to_string(), Text.value());
		}
	}

	Ok(Map)
}

/// Read every wire string in `Channel.rs`'s `DefineChannels!` table.
fn ChannelWires(Text:&str) -> Result<BTreeSet<String>, String> {
	let File = syn::parse_file(Text).map_err(|Cause| Cause.to_string())?;

	let mut Wires = BTreeSet::new();

	for Item in &File.items {
		if let Item::Macro(Each) = Item {
			if Each
				.mac
				.path
				.segments
				.last()
				.map(|Segment| Segment.ident == "DefineChannels")
				.unwrap_or(false)
			{
				// The macro body is `Variant => "wire", ...`; only string
				// literals sit at the top level of its token stream.
				for Tree in Each.mac.tokens.clone() {
					if let proc_macro2::TokenTree::Literal(Value) = Tree {
						if let Ok(Lit::Str(Text)) =
							syn::parse2::<Lit>(proc_macro2::TokenStream::from(
								proc_macro2::TokenTree::Literal(Value),
							)) {
							Wires.insert(Text.value());
						}
					}
				}
			}
		}
	}

	Ok(Wires)
}

/// Read every `WireName` row from `HandlerRegistry.json`.
fn RegistryWires(Text:&str) -> Result<BTreeSet<String>, String> {
	let Value:serde_json::Value =
		serde_json::from_str(Text).map_err(|Cause| Cause.to_string())?;

	let Rows =
		Value.get("Handlers").and_then(|Each| Each.as_array()).ok_or_else(
			|| "HandlerRegistry.json has no Handlers array".to_string(),
		)?;

	let mut Wires = BTreeSet::new();

	for Row in Rows {
		if let Some(Wire) = Row.get("WireName").and_then(|Each| Each.as_str()) {
			Wires.insert(Wire.to_string());
		}
	}

	Ok(Wires)
}

/// Extract the dispatch arms and cross-check against the channel and handler
/// registries.
#[test]
fn Dispatch_Routes_Resolve() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let DispatchPath = Root.join(
		"../Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs",
	);

	let RegistryPath = Root.join(
		"../Mountain/Configuration/Source/IPC/Generated/HandlerRegistry.json",
	);

	let ChannelPath =
		Root.join("../Common/Configuration/Source/IPC/Channel.rs");

	let VocabularyPath =
		Root.join("../../Substrate/Store/Source/Vocabulary.rs");

	let Ok(DispatchText) = std::fs::read_to_string(&DispatchPath) else {
		println!("NotEvaluated: {} is absent", DispatchPath.display());

		return;
	};

	let DispatchFile = syn::parse_file(&DispatchText).unwrap_or_else(|Cause| {
		panic!("DispatchMatch.rs did not parse: {Cause}")
	});

	let mut Visitor = Collector { Out:Extracted::default() };

	Visitor.visit_file(&DispatchFile);

	let Extracted = Visitor.Out;

	let VocabularyText = std::fs::read_to_string(&VocabularyPath)
		.unwrap_or_else(|Cause| panic!("Vocabulary.rs unreadable: {Cause}"));

	let Vocabulary = Vocabulary(&VocabularyText)
		.unwrap_or_else(|Cause| panic!("Vocabulary.rs did not parse: {Cause}"));

	let ChannelText = std::fs::read_to_string(&ChannelPath)
		.unwrap_or_else(|Cause| panic!("Channel.rs unreadable: {Cause}"));

	let Channel = ChannelWires(&ChannelText)
		.unwrap_or_else(|Cause| panic!("Channel.rs did not parse: {Cause}"));

	let RegistryText =
		std::fs::read_to_string(&RegistryPath).unwrap_or_else(|Cause| {
			panic!("HandlerRegistry.json unreadable: {Cause}")
		});

	let Registry = RegistryWires(&RegistryText).unwrap_or_else(|Cause| {
		panic!("HandlerRegistry.json did not parse: {Cause}")
	});

	// Resolve every referenced constant through the vocabulary table.
	let mut Unresolved:Vec<String> = Vec::new();

	let mut ConstWires:BTreeSet<String> = BTreeSet::new();

	for Name in Extracted.Consts.keys() {
		match Vocabulary.get(Name) {
			Some(Wire) => {
				ConstWires.insert(Wire.clone());
			},

			None => Unresolved.push(Name.clone()),
		}
	}

	// Every resolved wire must be a channel wire or a registry row.
	let mut Dangling:Vec<String> = Vec::new();

	for Wire in &ConstWires {
		if !Channel.contains(Wire) && !Registry.contains(Wire) {
			Dangling.push(Wire.clone());
		}
	}

	let Literals:BTreeSet<String> =
		Extracted.Literals.iter().cloned().collect();

	let DispatchWires:BTreeSet<String> =
		ConstWires.union(&Literals).cloned().collect();

	// The main routing table lives inside `Compositional::Trigger!`; its
	// `Rows` arms are not `syn::ExprMatch` nodes in the file's syntax tree,
	// so the token-group descent is what sees these literal wires.
	assert!(
		Literals.contains("cocoon:notify"),
		"the Trigger! Rows literal arm `cocoon:notify` was not extracted"
	);

	assert!(
		Literals.contains("cocoon:request"),
		"the Trigger! Rows literal arm `cocoon:request` was not extracted"
	);

	let DispatchOnly:Vec<String> =
		DispatchWires.difference(&Registry).cloned().collect();

	let RegistryOnly:Vec<String> =
		Registry.difference(&DispatchWires).cloned().collect();

	println!(
		"macros={} const_refs={} consts={} literal_wires={} dispatch_wires={} \
		 channel_wires={} registry_wires={}",
		Extracted.Macros,
		Extracted.Consts.values().sum::<usize>(),
		Extracted.Consts.len(),
		Literals.len(),
		DispatchWires.len(),
		Channel.len(),
		Registry.len(),
	);

	println!(
		"unresolved_consts={} dangling_wires={} dispatch_only={} registry_only={}",
		Unresolved.len(),
		Dangling.len(),
		DispatchOnly.len(),
		RegistryOnly.len(),
	);

	if !Unresolved.is_empty() {
		println!("Unresolved constants: {Unresolved:?}");
	}

	if !Dangling.is_empty() {
		println!("Dangling wires: {Dangling:?}");
	}

	if !DispatchOnly.is_empty() {
		println!("Dispatch-only wires: {DispatchOnly:?}");
	}

	if !RegistryOnly.is_empty() {
		println!("Registry-only wires: {RegistryOnly:?}");
	}

	// Non-vacuous guards.
	assert!(
		Extracted.Macros >= 1,
		"no Trigger!/Lookup! macro found in DispatchMatch.rs"
	);

	assert!(
		Extracted.Consts.len() >= 100,
		"only {} distinct IPC constants extracted",
		Extracted.Consts.len()
	);

	assert!(
		Registry.len() >= 200,
		"only {} HandlerRegistry rows read",
		Registry.len()
	);

	assert!(
		Unresolved.is_empty(),
		"{} Store::Vocabulary::IPC constants in dispatch arms are missing from \
		 Vocabulary.rs: {Unresolved:?}",
		Unresolved.len()
	);

	assert!(
		Dangling.is_empty(),
		"{} dispatch constants resolve to wires in neither Channel.rs nor \
		 HandlerRegistry.json: {Dangling:?}",
		Dangling.len()
	);
}

/// Asserts a `Compositional::Trigger!` `Rows` group is read from its token
/// stream even though the file has no `syn::ExprMatch` for its arms.
#[test]
fn Macro_Rows_Are_Read_Structurally() {
	let Text = r#"
		fn Route() {
			Compositional::Trigger! {
				Match: command.as_str(),
				Rows: {
					"cocoon:notify" => Notify(),
					"cocoon:request" => Request(),
					"prefix:guard" if command.starts_with("ignored:") => Other(),
				},
			};
		}
	"#;

	let File = syn::parse_file(Text).expect("the fixture must parse");

	let mut Visitor = Collector { Out:Extracted::default() };

	Visitor.visit_file(&File);

	let Extracted = Visitor.Out;

	assert_eq!(Extracted.Macros, 1);

	let Literals:BTreeSet<String> =
		Extracted.Literals.iter().cloned().collect();

	assert!(Literals.contains("cocoon:notify"));

	assert!(Literals.contains("cocoon:request"));

	// Only the arm pattern is a wire; the guard's string is not an arm.
	assert!(!Literals.contains("ignored:"));
}
