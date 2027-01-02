//! # Validate::Shard: shard-aware verification selection over Store::Shard
//!
//! ## Contract
//!
//! - Reuses `Store::Shard` as the single knowledge-shard taxonomy: `Names`
//!   lists `Store::Shard::All::Fn` in canonical order and `Normalize` resolves
//!   one requested shard name through `Store::Shard::Of::Name`, refusing an
//!   unknown name with the known list.
//! - `Of_Section(<section>)` maps a `Target/Knowledge.redb#<Section>` selector
//!   (or a bare section name) to the shard it reads: `Derived<Kind>` resolves
//!   through `Store::Shard::Of::Derived(Store::Derived::Kind::Enum)` to the
//!   `Derived` shard, `<Domain>.<Family>` and `<Domain>.<Family>.<ID>` resolve
//!   through `Store::Shard::Of::Name(<Domain>)`, and `Target/Knowledge.redb`
//!   without a section touches every shard.
//! - `Of_Path(<path>)` maps a changed file to the knowledge shards it can
//!   affect: `Substrate/Store/Source/<Domain>/...` and
//!   `Substrate/Store/Source/<Domain>.rs` to that domain shard (through
//!   `Store::Shard::Of::Name`), `Substrate/Store/Source/Derived*` to the
//!   `Derived` shard, `Substrate/Store/Source/Cache*` to the `Upstream` fact
//!   cache shard, and shared shard-owner or storage code
//!   (`Substrate/Store/Source/Shard*`, `Substrate/Store/Source/Library.rs`,
//!   `Substrate/Store/Source`, `Substrate/Store/Cargo.toml`,
//!   `Substrate/Tabular/**`) to every shard. Any other path affects no
//!   knowledge shard.
//! - `Of_Input` / `Of_Inputs` map one declared validator/gate input: `Digest`
//!   through `Of_Selector`, `File` through `Of_Path`, and the `Maintain` owner
//!   declaration to every shard (Maintain owns the knowledge flow); any other
//!   owner declaration affects no shard.
//! - `Of_Validator`, `Of_Gate`, `Of_Row`, `Of_Entry` and `Of_Test_Path` resolve
//!   one check's shard set from the existing declared metadata only
//!   (`Registry::Validators::Fn`, `Registry::Derivation::Gates::Fn`,
//!   `VerificationMatrix::Registry::Gate_Inputs`, `Gate::Checks`,
//!   `VerificationMatrix::Registry::Rows` and the generation-ledger rows); no
//!   second shard table, registry or persisted cache is created.
//! - `MUST NOT` execute a check, read a store row or write anything; every
//!   mapping is metadata and path classification.
//!
//! ## Limits
//!
//! - Shard membership comes from declared inputs and path ownership, not from
//!   runtime reads; a check whose reads are not declared is simply outside
//!   every shard request and still runs in the full matrix and under the
//!   existing owner/file/generator selection.
//! - A changed file outside the Store/Tabular tree and outside
//!   `Target/Knowledge.redb` names no shard; its impact is selected by the
//!   existing matrix row, generator, ledger, declaration and scenario mappings.

/// Schema tag of the shard-aware verification plan extension.
pub const Schema: &str = "Land.VerificationShard/1";

/// Every canonical knowledge shard name in `Store::Shard::All` order.
pub fn Names() -> Vec<String> {
	Store::Shard::All::Fn()
		.into_iter()
		.map(|Each| Each.Name().to_string())
		.collect()
}

/// Resolve one requested shard name to its canonical `Store::Shard` name.
pub fn Normalize(Name: &str) -> Result<String, String> {
	let Trimmed = Name.trim();

	Store::Shard::Of::Name(Trimmed)
		.map(|Each| Each.Name().to_string())
		.map_err(|Why| format!("{Why}; known: {}", Names().join(", ")))
}

/// Deduplicate and order shard names in `Store::Shard::All` order.
fn Ordered<'a>(Shards: impl IntoIterator<Item = &'a str>) -> Vec<String> {
	let Wanted: BBTreeSet<String> = Shards
		.into_iter()
		.map(|Each| Each.trim().to_string())
		.filter(|Each| !Each.is_empty())
		.collect();

	Store::Shard::All::Fn()
		.into_iter()
		.map(|Each| Each.Name().to_string())
		.filter(|Each| Wanted.contains(Each))
		.collect()
}

/// Knowledge shards named by one `Target/Knowledge.redb#<Section>` selector
/// or bare section name.
pub fn Of_Section(Section: &str) -> Vec<String> {
	let Raw = Section.trim();

	if Raw.is_empty() {
		return Vec::new();
	}

	if Raw == Common::Profile::Layout::Build::StoreFile::Const
		|| Raw == "Knowledge.redb"
	{
		return Names();
	}

	let Section = Common::Profile::Layout::Build::StoreFile::Strip_Selector(Raw)
		.unwrap_or(Raw)
		.trim();

	if Section.is_empty() {
		return Names();
	}

	if let Some(Kind_Name) = Section.strip_prefix("Derived") {
		for Kind in Store::Derived::Kind::All() {
			if Kind.Name() == Kind_Name {
				return vec![
					Store::Shard::Of::Derived(Kind).Name().to_string(),
				];
			}
		}

		return Vec::new();
	}

	let Domain = Section.split('.').next().unwrap_or("");

	match Store::Shard::Of::Name(Domain) {
		Ok(Shard) => vec![Shard.Name().to_string()],

		Err(_) => Vec::new(),
	}
}

/// Knowledge shards one root-relative changed path can affect.
pub fn Of_Path(Path: &str) -> Vec<String> {
	let Path = crate::Validate::Select::Normalize(Path);

	if Path.is_empty() {
		return Vec::new();
	}

	if Common::Profile::Layout::Build::StoreFile::Is_Selector(Path) {
		return Of_Section(&Path);
	}

	if let Some(Rest) = Path.strip_prefix("Substrate/Store/Source/") {
		if Rest.is_empty() {
			return Names();
		}

		let First = Rest.split('/').next().unwrap_or("");

		let Stem = First.strip_suffix(".rs").unwrap_or(First);

		match Stem {
			"Shard" | "Library" => return Names(),

			"Derived" => {
				return vec![
					Store::Shard::Enum::StoreShardEnum::Derived
						.Name()
						.to_string(),
				];
			},

			"Cache" => {
				return vec![
					Store::Shard::Enum::StoreShardEnum::Upstream
						.Name()
						.to_string(),
				];
			},

			_ => {},
		}

		if let Ok(Shard) = Store::Shard::Of::Name(Stem) {
			return vec![Shard.Name().to_string()];
		}

		return Names();
	}

	if Path == "Substrate/Store/Source"
		|| Path == "Substrate/Store/Cargo.toml"
		|| Path.starts_with("Substrate/Tabular/")
	{
		return Names();
	}

	Vec::new()
}

/// Knowledge shards one generation-ledger selector affects.
pub fn Of_Selector(Value: &str) -> Vec<String> {
	let Clean = Value.trim();

	if Clean.is_empty() {
		return Vec::new();
	}

	if Common::Profile::Layout::Build::StoreFile::Is_Selector(Clean) {
		return Of_Section(Clean);
	}

	let Base = Clean.split('#').next().unwrap_or("").trim();

	Of_Path(Base)
}

/// Knowledge shards one declared validator or gate input affects.
pub fn Of_Input(Input: &Input_Declaration) -> Vec<String> {
	match Input.Kind {
		Input_Kind::File => Of_Path(Input.Value),

		Input_Kind::Digest => Of_Selector(Input.Value),

		Input_Kind::Owner => {
			match Input.Value {
				"Maintain" => Names(),

				_ => Vec::new(),
			}
		},
	}
}

/// Union of the shards of every declared input, in canonical shard order.
pub fn Of_Inputs(Inputs: &[Input_Declaration]) -> Vec<String> {
	let Found: Vec<String> =
		Inputs.iter().flat_map(|Each| Of_Input(Each)).collect();

	Ordered(Found.iter().map(String::as_str))
}

/// Knowledge shards of one registered validator.
pub fn Of_Validator(Name: &str) -> Vec<String> {
	match crate::Registry::Validators::Fn()
		.iter()
		.find(|Each| Each.Name == Name)
	{
		Some(Row) => Of_Inputs(Row.Inputs),

		None => Vec::new(),
	}
}

/// Knowledge shards of one named gate (`Gate::Checks` row or derivation gate).
pub fn Of_Gate(Name: &str) -> Vec<String> {
	let mut Found: Vec<String> = Of_Inputs(crate::Gate::Checks::Inputs(Name));

	for Gate in crate::Registry::Derivation::Gates::Fn() {
		if Gate.Name == Name {
			Found.extend(Of_Inputs(Gate.Inputs));
		}
	}

	Ordered(Found.iter().map(String::as_str))
}

/// Knowledge shards of one verification-matrix row.
pub fn Of_Row(Row: &Row) -> Vec<String> {
	let mut Found: Vec<String> = Vec::new();

	Found.extend(Of_Path(Row.Source));

	for Test in Row.Unit_Tests {
		Found.extend(Of_Path(Test.Path));
	}

	for Test in Row.Vitest_Tests {
		Found.extend(Of_Path(Test.Path));
	}

	for Evidence in Row.Evidence {
		if !Evidence.Path.contains('<') {
			Found.extend(Of_Path(Evidence.Path));
		}
	}

	Ordered(Found.iter().map(String::as_str))
}

/// Knowledge shards of one generation-ledger row.
pub fn Of_Entry(
	Inputs: &[&str],

	Outputs: &[&str],

	Source: &str,
) -> Vec<String> {
	let mut Found: Vec<String> = Vec::new();

	for Input in Inputs {
		Found.extend(Of_Selector(Input));
	}

	for Output in Outputs {
		Found.extend(Of_Selector(Output));
	}

	Found.extend(Of_Path(Source));

	Ordered(Found.iter().map(String::as_str))
}

/// Knowledge shards of one test anchor or test file path.
pub fn Of_Test_Path(Path: &str) -> Vec<String> { Of_Path(Path) }

/// Group ordered names by the first shard each name maps to; names with no
/// shard stay in the `""` group. Group order follows `Store::Shard::All`.
pub fn Group(
	Names: &[String],

	Shard_Of: impl Fn(&str) -> Vec<String>,
) -> Vec<(String, Vec<String>)> {
	let mut Groups: BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	for Name in Names {
		let Key = Shard_Of(Name).into_iter().next().unwrap_or_else(String::new);

		Groups.entry(Key).or_default().push(Name.clone());
	}

	let Order: Vec<String> = Names_Order();

	let mut Out: Vec<(String, Vec<String>)> = Vec::new();

	for Shard in Order {
		if let Some(Members) = Groups.remove(&Shard) {
			Out.push((Shard, Members));
		}
	}

	if let Some(Unsharded) = Groups.remove("") {
		Out.push((String::new(), Unsharded));
	}

	for (Key, Members) in Groups {
		Out.push((Key, Members));
	}

	Out
}

fn Names_Order() -> Vec<String> { Names() }

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use ::GeneratorRegistry::Input::Input_Declaration::Struct as Input_Declaration;
use ::GeneratorRegistry::Input::Input_Kind::Enum as Input_Kind;
use ::VerificationMatrix::Model::Row;
