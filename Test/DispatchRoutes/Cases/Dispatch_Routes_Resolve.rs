//! # Test::DispatchRoutes::Cases::Dispatch_Routes_Resolve: Extract the dispatch arms and cross-check against the canonical IPC descriptor channel table.

/// Extract the dispatch arms and cross-check against the canonical IPC
/// descriptor channel table.
#[test]
fn Dispatch_Routes_Resolve() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let DispatchPath = Root.join(
		"../Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs",
	);

	let VocabularyPath =
		Root.join("../../Substrate/Store/Source/Foundation/Vocabulary.rs");

	let Ok(DispatchText) = std::fs::read_to_string(&DispatchPath) else {
		println!("NotEvaluated: {} is absent", DispatchPath.display());

		return;
	};

	let DispatchFile = syn::parse_file(&DispatchText).unwrap_or_else(|Cause| {
		panic!("DispatchMatch.rs did not parse: {Cause}")
	});

	let mut Visitor = Collector { Out: Extracted::default() };

	Visitor.visit_file(&DispatchFile);

	let Extracted = Visitor.Out;

	let Vocabulary = Vocabulary(&VocabularyPath).unwrap_or_else(|Cause| {
		panic!("the store vocabulary tree is unreadable: {Cause}")
	});

	let Channel: BBTreeSet<String> = Common::IPC::Descriptor::Table::Channels()
		.iter()
		.map(|Each| Each.Wire.to_string())
		.collect();

	assert!(
		Channel.len() >= 100,
		"only {} descriptor channel wires read",
		Channel.len()
	);

	// Resolve every referenced constant through the vocabulary table.
	let mut Unresolved: Vec<String> = Vec::new();

	let mut ConstWires: BBTreeSet<String> = BBTreeSet::new();

	for Name in Extracted.Consts.keys() {
		match Vocabulary.get(Name) {
			Some(Wire) => {
				ConstWires.insert(Wire.clone());
			},

			None => Unresolved.push(Name.clone()),
		}
	}

	// Every resolved wire must be a canonical descriptor channel wire.
	let mut Dangling: Vec<String> = Vec::new();

	for Wire in &ConstWires {
		if !Channel.contains(Wire) {
			Dangling.push(Wire.clone());
		}
	}

	let Literals: BBTreeSet<String> =
		Extracted.Literals.iter().cloned().collect();

	let DispatchWires: BBTreeSet<String> =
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

	println!(
		"macros={} const_refs={} consts={} literal_wires={} dispatch_wires={} \
		 channel_wires={}",
		Extracted.Macros,
		Extracted.Consts.values().sum::<usize>(),
		Extracted.Consts.len(),
		Literals.len(),
		DispatchWires.len(),
		Channel.len(),
	);

	println!(
		"unresolved_consts={} dangling_wires={}",
		Unresolved.len(),
		Dangling.len(),
	);

	if !Unresolved.is_empty() {
		println!("Unresolved constants: {Unresolved:?}");
	}

	if !Dangling.is_empty() {
		println!("Dangling wires: {Dangling:?}");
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
		Unresolved.is_empty(),
		"{} Store::Foundation::Vocabulary::IPC constants in dispatch arms are \
		 missing from the store vocabulary tree: {Unresolved:?}",
		Unresolved.len()
	);

	assert!(
		Dangling.is_empty(),
		"{} dispatch constants resolve to wires absent from the IPC Descriptor channel table: {Dangling:?}",
		Dangling.len()
	);
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeSet;
use syn::visit::Visit;

use crate::Support::{
	Collector::SupportCollectorRow as Collector,
	Extracted::SupportExtracted as Extracted,
	Vocabulary::Fn as Vocabulary,
};
