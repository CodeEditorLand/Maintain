//! # Test::DispatchRoutes::Cases::Dispatch_Routes_Resolve: Extract the dispatch arms and cross-check against the channel and handler registries.

/// Extract the dispatch arms and cross-check against the channel and handler
/// registries.
#[test]
fn Fn() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let DispatchPath = Root.join(
		"../Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs",
	);

	let RegistryPath = Root.join(
		"../Mountain/Configuration/Source/IPC/Generated/HandlerRegistry.json",
	);

	let ChannelPath =
		Root.join("../Common/Configuration/Source/Workbench/IPC/Channel.rs");

	let VocabularyPath =
		Root.join("../../Substrate/Store/Source/Foundation/Vocabulary.rs");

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
		"{} Store::Foundation::Vocabulary::IPC constants in dispatch arms are \
		 missing from Vocabulary.rs: {Unresolved:?}",
		Unresolved.len()
	);

	assert!(
		Dangling.is_empty(),
		"{} dispatch constants resolve to wires in neither Channel.rs nor \
		 HandlerRegistry.json: {Dangling:?}",
		Dangling.len()
	);
}

use std::{collections::BTreeSet, path::PathBuf};

use syn::visit::Visit;

use crate::Support::ChannelWires::Fn as ChannelWires;
use crate::Support::Collector::Struct as Collector;
use crate::Support::Extracted::Struct as Extracted;
use crate::Support::RegistryWires::Fn as RegistryWires;
use crate::Support::Vocabulary::Fn as Vocabulary;
