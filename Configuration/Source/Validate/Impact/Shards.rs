//! # Validate::Impact::Shards: knowledge-shard impact over the impact graph
//!
//! ## Contract
//!
//! - `Of_Section(<section>)`: the `Store::Shard` shards one
//!   `Target/Knowledge.redb#<Section>` selector or bare section name reads,
//!   delegated to `Validate::Shard::Of_Section`.
//! - `Of_File(<path>)`: the shards one changed root-relative path can affect:
//!   `Validate::Shard::Of_Path`, the shards of every `Rest::Fact::Family` fed
//!   by the file (through `Rest::Fact::Family::Of`), and the shards of every
//!   generation-ledger row whose source, inputs or outputs match the path
//!   (through `Validate::Shard::Of_Entry` and the row's fact-family selectors).
//! - `Of_Owner(<name>)`: the shards of every generation-ledger row the owner
//!   owns; the `Maintain` owner covers every shard.
//! - `Of_Generator(<id>)`: the shards of one generator, derivation or other
//!   artifact row (by ledger id or derivation alias) and of the fact families
//!   its inputs and outputs name.
//! - `Ordered`: deduplicate and order shard names in `Store::Shard::All` order;
//!   every query returns canonical shard names only.
//! - `MUST NOT` create a second shard taxonomy: `Store::Shard` owns the closed
//!   set and `Validate::Shard` owns the check/section/path mapping.
//!
//! ## Limits
//!
//! - File matching is metadata path classification through the
//!   `Validate::Select` matcher; it does not read files.
//! - A path outside every ledger row and every fact-family input names no
//!   shard, matching `Validate::Shard::Of_Path`.

/// Knowledge shards of one `Target/Knowledge.redb#<Section>` selector or bare
/// section name.
pub fn Of_Section(Section: &str) -> Vec<String> {
	crate::Validate::Shard::Of_Section(Section)
}

/// Knowledge shards one changed root-relative path can affect.
pub fn Of_File(Path: &str) -> Vec<String> {
	let Normal = crate::Validate::Select::Normalize(Path);

	if Normal.is_empty() {
		return Vec::new();
	}

	let mut Found: Vec<String> = crate::Validate::Shard::Of_Path(&Normal);

	for Family in Rest::Fact::Family::Of(&Normal) {
		for Section in Family.Sections {
			Found.extend(crate::Validate::Shard::Of_Section(Section));
		}
	}

	for Entry in crate::Validate::Impact::Graph::Entries() {
		let Matched =
			crate::Validate::Select::Source_Matches(Entry.Source, &Normal)
				|| Entry.Inputs.iter().any(|Input| {
					crate::Validate::Select::Input_Matches(Input, &Normal)
				})
				|| Entry.Outputs.iter().any(|Output| {
					crate::Validate::Select::Output_Matches(Output, &Normal)
				});

		if Matched {
			Found.extend(Entry_Shards(
				Entry.Inputs,
				Entry.Outputs,
				Entry.Source,
			));
		}
	}

	Ordered(&Found)
}

/// Knowledge shards one `Registry::Owners` owner can affect.
pub fn Of_Owner(Name: &str) -> Vec<String> {
	let mut Found: Vec<String> = Vec::new();

	if Name == "Maintain" {
		Found.extend(crate::Validate::Shard::Names());
	}

	for Owner in ::GeneratorRegistry::Owner::Owners::Fn() {
		if Owner.Name != Name {
			continue;
		}

		for Entry in crate::Validate::Impact::Graph::Entries() {
			if Entry.Owner == Name
				|| crate::Validate::Select::Path_Matches(
					Entry.Source,
					Owner.Root,
				) {
				Found.extend(Entry_Shards(
					Entry.Inputs,
					Entry.Outputs,
					Entry.Source,
				));
			}
		}
	}

	Ordered(&Found)
}

/// Knowledge shards one generation-ledger row (by ledger id or derivation
/// alias) can affect.
pub fn Of_Generator(ID: &str) -> Vec<String> {
	for Entry in crate::Validate::Impact::Graph::Entries() {
		if Entry.ID == ID || Entry.Alias == ID {
			return Ordered(&Entry_Shards(
				Entry.Inputs,
				Entry.Outputs,
				Entry.Source,
			));
		}
	}

	Vec::new()
}

/// Deduplicate and order shard names in `Store::Shard::All` order.
pub fn Ordered(Found: &[String]) -> Vec<String> {
	let Wanted: BBTreeSet<&str> = Found
		.iter()
		.map(String::as_str)
		.filter(|Each| !Each.is_empty())
		.collect();

	Store::Shard::All::Fn()
		.into_iter()
		.map(|Each| Each.Name().to_string())
		.filter(|Each| Wanted.contains(Each.as_str()))
		.collect()
}

fn Entry_Shards(
	Inputs: &[&str],

	Outputs: &[&str],

	Source: &str,
) -> Vec<String> {
	let mut Found: Vec<String> =
		crate::Validate::Shard::Of_Entry(Inputs, Outputs, Source);

	for Selector in Inputs.iter().chain(Outputs.iter()) {
		for Family in Rest::Fact::Family::Of_Section(Selector) {
			for Section in Family.Sections {
				Found.extend(crate::Validate::Shard::Of_Section(Section));
			}
		}
	}

	Found
}

use bbtree::unsync::BBTreeSet;
