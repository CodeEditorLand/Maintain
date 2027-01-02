//! # Validate::Select: deterministic change-impact verification selection
//!
//! ## Contract
//!
//! - `Request`: the selection inputs: `Changed` (git working-tree changes
//!   across the Land root and every nested submodule), `Affected` (explicit
//!   Land-root-relative paths), `Owners` (`Registry::Owners` names) and
//!   `Generators` (`Registry::Generators`, `Registry::Derivations` or
//!   `Registry::Other_Artifacts` ids).
//! - `Build(Root, Request) -> Result<Plan, String>`: maps every changed file
//!   through the existing owners only:
//!   - `VerificationMatrix::Registry::Rows()`: row `Source` (including the
//!     module directory of a `*.rs` source), unit/vitest anchors, evidence
//!     paths and embedded scenario definitions select the row's structural
//!     gates, unit/vitest tests, packaged probes and negative controls;
//!   - `Registry::Generators()`, `Registry::Derivations()` and
//!     `Registry::Other_Artifacts()`: generator/ledger `Source`, `Inputs`
//!     (paths, directories and globs) and `Outputs` select the row, its `Gate`
//!     and the ledger consumers of its outputs;
//!   - `Scenario::Builtin`: definition files map to scenario ids and
//!     `Builtin.rs` owns every embedded definition.
//! - A selected validator expands to every matrix row that declares it; a
//!   selected gate expands to every matrix row that declares it; a ledger
//!   `Gate` that names a registered validator selects that validator and a
//!   named gate selects the gate.
//! - Explicit validator/gate input declarations (`Registry::Validators::Fn`,
//!   `Registry::Derivation::Gates::Fn`,
//!   `VerificationMatrix::Registry::Gate_Inputs`) are `File`
//!   (path/directory/glob), `Owner` (`Registry::Owners` name) and `Digest`
//!   (ledger input/output selector) declarations. A changed file or explicit
//!   `--Owner` that matches a declared input selects that validator or gate
//!   directly; a selected generator/ledger entry matches declarations by its
//!   `Source`, `Inputs`, `Outputs`, owner and selectors. Broad generator
//!   changes therefore narrow to the validators and gates that declare their
//!   inputs instead of falling back to the full matrix.
//! - Shard-aware selection (`--Shard` / `Request.Shards`): every requested
//!   knowledge shard is resolved through `Validate::Shard` over `Store::Shard`.
//!   A changed file or ledger selector that names a Store knowledge shard
//!   (`Substrate/Store/Source/<Domain>/...`, `Target/Knowledge.redb#<Section>`)
//!   selects every validator, gate and matrix row whose declared inputs map to
//!   that shard; an explicit shard selects the same set with a deterministic
//!   reason. `Plan.Shards` records the selected shards in `Store::Shard::All`
//!   order; the full plan lists every shard and an unchanged plan lists none.
//! - `Full_Fallback`: any changed file with no matrix row, generator, ledger or
//!   scenario mapping selects the complete matrix (every validator, gate,
//!   unit/vitest anchor, scenario and packaged probe) and lists the file in
//!   `Unmapped`; coverage is never narrowed on unknown impact.
//! - `Plan::To_JSON` and `Plan::Print`: every selected check carries its
//!   reasons; lists are emitted in registry/matrix/builtin order, independent
//!   of input order, so the plan is deterministic.
//! - `MUST NOT` execute a validator, gate, test, scenario or build; the
//!   selector is metadata reading plus read-only `git status` for `--Changed`.
//!
//! ## Limits
//!
//! - Impact is declared by the existing metadata and the explicit
//!   validator/gate input declarations. A file that no matrix row, generator
//!   row, ledger row, scenario definition or declared input names is reported
//!   as unmapped and falls back to the full matrix; the selector does not guess
//!   by scanning validator source text.
//! - `--Changed` reads `git status --porcelain --untracked-files=all` in the
//!   root repository and every nested `.gitmodules` path; a missing git or a
//!   failing status is an error, not an empty selection.
//! - A generator/ledger `Gate` that is a named gate (not a validator) is
//!   reported in `Gates`; the selector does not pretend that an unrelated
//!   validator covers it.

/// Schema tag of the serialized impact plan.
pub const Schema: &str = "Land.ImpactSelection/1";

/// Land-root-relative source of the embedded scenario definitions.
pub const Builtin_Source: &str = "Element/Maintain/Scenario/Source/Builtin.rs";

/// Directory of the embedded scenario TOML definitions.
pub const Definition_Prefix: &str =
	"Element/Maintain/Scenario/Source/Definition/";

/// The selection inputs of one plan.
#[derive(Debug, Clone, Default)]
pub struct Request {
	/// Include uncommitted git working-tree changes across nested submodules.
	pub Changed: bool,

	/// Explicit changed paths, Land-root relative or absolute under the root.
	pub Affected: Vec<String>,

	/// `Registry::Owners` names whose owned checks are selected.
	pub Owners: Vec<String>,

	/// Generation-ledger ids whose checks are selected.
	pub Generators: Vec<String>,

	/// `Store::Shard` names whose knowledge-shard checks are selected.
	pub Shards: Vec<String>,
}

impl Request {
	/// Whether any explicit selection input was supplied.
	pub fn Explicit(&self) -> bool {
		self.Changed
			|| !self.Affected.is_empty()
			|| !self.Owners.is_empty()
			|| !self.Generators.is_empty()
			|| !self.Shards.is_empty()
	}
}

/// How the plan was produced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
	/// No selection input: the complete verification matrix.
	Full,

	/// At least one changed file is unmapped: the complete matrix.
	Full_Fallback,

	/// Metadata-declared checks only.
	Selected,

	/// `--Changed` found no changed files and no other input was given.
	Unchanged,
}

impl Mode {
	/// The lower-case wire spelling.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::Full => "full",

			Self::Full_Fallback => "full-fallback",

			Self::Selected => "selected",

			Self::Unchanged => "unchanged",
		}
	}
}

/// One selected check with the reasons it is included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selected {
	/// Validator, gate, row, generator, anchor, scenario or probe key.
	pub Name: String,

	/// Deterministic reasons this check is selected.
	pub Reasons: Vec<String>,
}

/// One owner that contains a changed file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Owner_Hit {
	/// `Registry::Owners` name.
	pub Name: String,

	/// Sorted changed files under the owner root.
	pub Files: Vec<String>,
}

/// One deterministic change-impact verification plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
	/// How the plan was produced.
	pub Mode: Mode,

	/// Sorted changed files the plan is based on.
	pub Changed: Vec<String>,

	/// Changed files no metadata row maps; non-empty only in fallback mode.
	pub Unmapped: Vec<String>,

	/// Owners that contain changed files, in registry order.
	pub Owners: Vec<Owner_Hit>,

	/// Selected verification-matrix rows, in matrix order.
	pub Rows: Vec<Selected>,

	/// Selected generator/ledger rows, in ledger order.
	pub Generators: Vec<Selected>,

	/// Selected validators, in `Registry::Validators::Fn` order.
	pub Validators: Vec<Selected>,

	/// Selected named gates, in declaration order.
	pub Gates: Vec<Selected>,

	/// Selected Rust test anchors (`<path>#<name>`), in matrix order.
	pub Unit_Tests: Vec<Selected>,

	/// Selected vitest anchors (`<path>#<title>`), in matrix order.
	pub Vitest_Tests: Vec<Selected>,

	/// Selected built-in scenario ids, in `Builtin::Identifiers` order.
	pub Scenarios: Vec<Selected>,

	/// Selected packaged probes (`<scenario>#<token>`), in matrix order.
	pub Probes: Vec<Selected>,

	/// Selected knowledge shards, in `Store::Shard::All` order.
	pub Shards: Vec<Selected>,

	/// Plan notes (fallback and unchanged explanations).
	pub Notes: Vec<String>,
}

impl Plan {
	/// The selected validator names in execution order.
	pub fn Validator_Names(&self) -> Vec<String> {
		self.Validators.iter().map(|Each| Each.Name.clone()).collect()
	}

	/// Restrict the validator column to `Only` names; other columns stay as
	/// selected.
	pub fn Restrict_Validators(&mut self, Only: &[String]) {
		self.Validators
			.retain(|Each| Only.iter().any(|Name| Name == &Each.Name));
	}

	/// Selected-vs-total counts for every verification column; the selection
	/// savings surface reused by Gate/Validate JSON reports and summaries.
	pub fn Savings_JSON(&self) -> serde_json::Value {
		let Rows = ::VerificationMatrix::Registry::Rows();

		let Entries = Entries();

		let mut Generator_IDs: Vec<&str> =
			Entries.iter().map(|Each| Each.ID).collect();

		Generator_IDs.sort();

		Generator_IDs.dedup();

		serde_json::json!({
			"gates": {
				"selected": self.Gates.len(),
				"total": crate::Gate::Checks::All().len()

					+ crate::Registry::Derivation::Gates::Fn().len(),
			},
			"generators": {
				"selected": self.Generators.len(),
				"total": Generator_IDs.len(),
			},
			"mode": self.Mode.Label(),
			"probes": {
				"selected": self.Probes.len(),
				"total": Probe_Order(Rows).len(),
			},
			"rows": {
				"selected": self.Rows.len(),
				"total": Rows.len(),
			},
			"scenarios": {
				"selected": self.Scenarios.len(),
				"total": ::Scenario::Builtin::Identifiers().len(),
			},
			"shards": {
				"selected": self.Shards.len(),
				"total": crate::Validate::Shard::Names().len(),
			},
			"unit_tests": {
				"selected": self.Unit_Tests.len(),
				"total": Anchor_Order(Rows, true).len(),
			},
			"validators": {
				"selected": self.Validators.len(),
				"total": crate::Registry::Validators::Fn().len(),
			},
			"vitest_tests": {
				"selected": self.Vitest_Tests.len(),
				"total": Anchor_Order(Rows, false).len(),
			},
		})
	}

	/// The serialized plan (`Land.ImpactSelection/1`).
	pub fn To_JSON(&self) -> serde_json::Value {
		let Probes: Vec<serde_json::Value> = self
			.Probes
			.iter()
			.map(|Each| {
				let (Scenario, Token) = Each
					.Name
					.split_once('#')
					.unwrap_or((Each.Name.as_str(), ""));

				serde_json::json!({
					"reasons": Each.Reasons,
					"scenario": Scenario,
					"token": Token,
				})
			})
			.collect();

		serde_json::json!({
			"changed": self.Changed,
			"gates": Selected_JSON(&self.Gates),
			"generators": Selected_JSON(&self.Generators),
			"mode": self.Mode.Label(),
			"notes": self.Notes,
			"owners": self
				.Owners
				.iter()
				.map(|Each| {
					serde_json::json!({
						"files": Each.Files,
						"name": Each.Name,
					})
				})
				.collect::<Vec<_>>(),
			"probes": Probes,
			"rows": Selected_JSON(&self.Rows),
			"scenarios": Selected_JSON(&self.Scenarios),
			"schema": Schema,
			"shards": Selected_JSON(&self.Shards),
			"unit_tests": Selected_JSON(&self.Unit_Tests),
			"unmapped": self.Unmapped,
			"validators": Selected_JSON(&self.Validators),
			"vitest_tests": Selected_JSON(&self.Vitest_Tests),
		})
	}

	/// Print the plan as deterministic `SELECT` lines; `Quiet` prints only the
	/// summary line.
	pub fn Print(&self, Quiet: bool) {
		println!(
			"SELECT  mode={} changed={} unmapped={} rows={} generators={} validators={}/{} gates={} unit-tests={} vitest-tests={} scenarios={} probes={} shards={}",
			self.Mode.Label(),
			self.Changed.len(),
			self.Unmapped.len(),
			self.Rows.len(),
			self.Generators.len(),
			self.Validators.len(),
			crate::Registry::Validators::Fn().len(),
			self.Gates.len(),
			self.Unit_Tests.len(),
			self.Vitest_Tests.len(),
			self.Scenarios.len(),
			self.Probes.len(),
			self.Shards.len()
		);

		if Quiet {
			return;
		}

		for Note in &self.Notes {
			println!("SELECT  note :: {Note}");
		}

		for (Index, File) in self.Unmapped.iter().enumerate() {
			if Index >= 20 {
				println!(
					"SELECT  unmapped (+{} more; use --JSON for the full list)",
					self.Unmapped.len() - 20
				);

				break;
			}

			println!(
				"SELECT  unmapped {File} :: no matrix row, generator, ledger or scenario mapping"
			);
		}

		for Owner in &self.Owners {
			println!(
				"SELECT  owner {} :: {}",
				Owner.Name,
				Owner.Files.join(", ")
			);
		}

		for Each in &self.Shards {
			Print_Selected("shard", Each);
		}

		for Each in &self.Rows {
			Print_Selected("row", Each);
		}

		for Each in &self.Generators {
			Print_Selected("generator", Each);
		}

		for Each in &self.Validators {
			Print_Selected("validator", Each);
		}

		for Each in &self.Gates {
			Print_Selected("gate", Each);
		}

		for Each in &self.Unit_Tests {
			Print_Selected("unit-test", Each);
		}

		for Each in &self.Vitest_Tests {
			Print_Selected("vitest-test", Each);
		}

		for Each in &self.Scenarios {
			Print_Selected("scenario", Each);
		}

		for Each in &self.Probes {
			Print_Selected("probe", Each);
		}
	}
}

fn Selected_JSON(List: &[Selected]) -> Vec<serde_json::Value> {
	List.iter()
		.map(|Each| {
			serde_json::json!({
				"name": Each.Name,
				"reasons": Each.Reasons,
			})
		})
		.collect()
}

fn Print_Selected(Kind: &str, Each: &Selected) {
	println!("SELECT  {} {} :: {}", Kind, Each.Name, Each.Reasons.join("; "));
}

/// One generator or generation-ledger row projected into a uniform matcher.
#[derive(Clone, Copy)]
enum Entry_Kind {
	Generator,

	Derivation,

	Artifact,
}

impl Entry_Kind {
	fn Label(&self) -> &'static str {
		match self {
			Self::Generator => "generator",

			Self::Derivation => "ledger row",

			Self::Artifact => "ledger row",
		}
	}
}

#[derive(Clone, Copy)]
struct Entry {
	Kind: Entry_Kind,

	ID: &'static str,

	Alias: &'static str,

	Owner: &'static str,

	Source: &'static str,

	Inputs: &'static [&'static str],

	Outputs: &'static [&'static str],

	Gate: &'static str,
}

fn Entries() -> Vec<Entry> {
	let mut Out: Vec<Entry> = Vec::new();

	for Each in ::GeneratorRegistry::Generator::Generators::Fn() {
		Out.push(Entry {
			Kind: Entry_Kind::Generator,

			ID: Each.ID,

			Alias: "",

			Owner: Each.Owner,

			Source: Each.Source,

			Inputs: Each.Inputs,

			Outputs: Each.Outputs,

			Gate: Each.Gate,
		});
	}

	for Each in ::GeneratorRegistry::Derivation::Derivations::Fn() {
		Out.push(Entry {
			Kind: Entry_Kind::Derivation,

			ID: Each.Ledger.ID,

			Alias: Each.ID,

			Owner: Each.Ledger.Domain,

			Source: Each.Ledger.Source,

			Inputs: Each.Ledger.Inputs,

			Outputs: Each.Ledger.Outputs,

			Gate: Each.Ledger.Gate,
		});
	}

	for Each in ::GeneratorRegistry::Artifact::Other_Artifacts::Fn() {
		Out.push(Entry {
			Kind: Entry_Kind::Artifact,

			ID: Each.Ledger.ID,

			Alias: "",

			Owner: Each.Ledger.Domain,

			Source: Each.Ledger.Source,

			Inputs: Each.Ledger.Inputs,

			Outputs: Each.Ledger.Outputs,

			Gate: Each.Ledger.Gate,
		});
	}

	Out
}

/// One explicit validator or gate input declaration flattened for matching.
#[derive(Clone, Copy)]
struct Declared_Input {
	Is_Validator: bool,

	Name: &'static str,

	Input: &'static Input_Declaration,
}

fn Declarations() -> Vec<Declared_Input> {
	let mut Out: Vec<Declared_Input> = Vec::new();

	for Validator in crate::Registry::Validators::Fn() {
		for Input in Validator.Inputs {
			Out.push(Declared_Input {
				Is_Validator: true,

				Name: Validator.Name,

				Input,
			});
		}
	}

	for Gate in crate::Registry::Derivation::Gates::Fn() {
		for Input in Gate.Inputs {
			Out.push(Declared_Input {
				Is_Validator: false,

				Name: Gate.Name,

				Input,
			});
		}
	}

	for Gate in ::VerificationMatrix::Registry::Gate_Inputs() {
		for Input in Gate.Inputs {
			Out.push(Declared_Input {
				Is_Validator: false,

				Name: Gate.Name,

				Input,
			});
		}
	}

	let Named: Vec<&str> = ::VerificationMatrix::Registry::Gate_Inputs()
		.iter()
		.map(|Each| Each.Name)
		.collect();

	for Check in crate::Gate::Checks::All() {
		if Named.iter().any(|Name| *Name == Check.Name) {
			continue;
		}

		for Input in Check.Inputs {
			Out.push(Declared_Input {
				Is_Validator: false,

				Name: Check.Name,

				Input,
			});
		}
	}

	Out
}

fn Declaration_Kind(Declaration: &Declared_Input) -> &'static str {
	match Declaration.Is_Validator {
		true => "validator",

		false => "gate",
	}
}

fn Add_Declaration(
	Acc: &mut Accum,

	Declaration: &Declared_Input,

	Reason: String,
) -> bool {
	match Declaration.Is_Validator {
		true => Add(&mut Acc.Validators, Declaration.Name, Reason),

		false => Add(&mut Acc.Gates, Declaration.Name, Reason),
	}
}

fn Owner_Root(Name: &str) -> Option<&'static str> {
	::GeneratorRegistry::Owner::Owners::Fn()
		.iter()
		.find(|Each| Each.Name == Name)
		.map(|Each| Each.Root)
}

fn Declaration_Matches_File(Input: &Input_Declaration, File: &str) -> bool {
	match Input.Kind {
		Input_Kind::File => Input_Matches(Input.Value, File),

		Input_Kind::Owner => {
			Owner_Root(Input.Value)
				.map(|Root| Path_Matches(File, Root))
				.unwrap_or(false)
		},

		Input_Kind::Digest => {
			let Path = Input.Value.split('#').next().unwrap_or("").trim();

			!Path.is_empty() && Path_Matches(File, Path)
		},
	}
}

fn Declaration_Matches_Owner(
	Input: &Input_Declaration,

	Owner: &::GeneratorRegistry::Owner::Struct,
) -> bool {
	match Input.Kind {
		Input_Kind::File => Path_Matches(Input.Value, Owner.Root),

		Input_Kind::Owner => Input.Value == Owner.Name,

		Input_Kind::Digest => {
			let Path = Input.Value.split('#').next().unwrap_or("").trim();

			!Path.is_empty() && Path_Matches(Path, Owner.Root)
		},
	}
}

fn Declaration_Matches_Entry(Input: &Input_Declaration, Entry: &Entry) -> bool {
	match Input.Kind {
		Input_Kind::File => {
			Input_Matches(Input.Value, Entry.Source)
				|| Source_Matches(Input.Value, Entry.Source)
				|| Entry.Inputs.iter().any(|Each| {
					Input_Matches(Input.Value, Each)
						|| Input_Matches(Each, Input.Value)
				})
				|| Entry
					.Outputs
					.iter()
					.any(|Each| Output_Matches(Each, Input.Value))
		},

		Input_Kind::Owner => {
			Entry.Owner == Input.Value
				|| Owner_Root(Input.Value)
					.map(|Root| {
						Path_Matches(Entry.Source, Root)
							|| Source_Matches(Entry.Source, Root)
					})
					.unwrap_or(false)
		},

		Input_Kind::Digest => {
			Entry.Inputs.iter().chain(Entry.Outputs.iter()).any(|Each| {
				Selector_Matches(Each, Input.Value)
					|| Selector_Matches(Input.Value, Each)
			})
		},
	}
}

#[derive(Default)]
struct Accum {
	Rows: BBTreeMap<String, BBTreeSet<String>>,

	Generators: BBTreeMap<String, BBTreeSet<String>>,

	Validators: BBTreeMap<String, BBTreeSet<String>>,

	Gates: BBTreeMap<String, BBTreeSet<String>>,

	Unit_Tests: BBTreeMap<String, BBTreeSet<String>>,

	Vitest_Tests: BBTreeMap<String, BBTreeSet<String>>,

	Scenarios: BBTreeMap<String, BBTreeSet<String>>,

	Probes: BBTreeMap<String, BBTreeSet<String>>,

	Owners: BBTreeMap<String, BBTreeSet<String>>,

	Shards: BBTreeMap<String, BBTreeSet<String>>,

	Notes: BBTreeSet<String>,
}

fn Add(
	Map: &mut BBTreeMap<String, BBTreeSet<String>>,

	Name: &str,

	Reason: String,
) -> bool {
	Map.entry(Name.to_string()).or_default().insert(Reason)
}

fn Select_Shard(Acc: &mut Accum, Name: &str, Reason: String) -> bool {
	Add(&mut Acc.Shards, Name, Reason)
}

#[allow(clippy::too_many_arguments)]
fn Expand_Shard(
	Acc: &mut Accum,

	Shard: &str,

	Reason: &str,

	Validator_Shards: &BBTreeMap<String, Vec<String>>,

	Gate_Shards: &BBTreeMap<String, Vec<String>>,

	Row_Shards: &BBTreeMap<String, Vec<String>>,

	Rows: &[Row],
) -> bool {
	let mut Added = false;

	for (Name, Shards) in Validator_Shards {
		if Shards.iter().any(|Each| Each == Shard)
			&& Add(
				&mut Acc.Validators,
				Name,
				format!(
					"{Reason}: validator {Name} reads knowledge shard {Shard}"
				),
			) {
			Added = true;
		}
	}

	for (Name, Shards) in Gate_Shards {
		if Shards.iter().any(|Each| Each == Shard)
			&& Add(
				&mut Acc.Gates,
				Name,
				format!("{Reason}: gate {Name} reads knowledge shard {Shard}"),
			) {
			Added = true;
		}
	}

	for Row in Rows {
		if Row_Shards
			.get(Row.ID)
			.is_some_and(|Shards| Shards.iter().any(|Each| Each == Shard))
		{
			let Was = Acc.Rows.contains_key(Row.ID);

			Select_Row(
				Acc,
				Row,
				format!(
					"{Reason}: matrix row {} reads knowledge shard {Shard}",
					Row.ID
				),
			);

			if !Was {
				Added = true;
			}
		}
	}

	Added
}

/// Build the deterministic impact plan for `Request` against `Root`.
pub fn Build(Root: &Path, Request: &Request) -> Result<Plan, String> {
	let Changed = match Request.Changed {
		true => Changed_Files(Root)?,

		false => Vec::new(),
	};

	Build_With_Changed(Root, Request, Changed)
}

/// Build the deterministic impact plan for `Request` against `Root` from an
/// explicit changed-file list; `Build` calls this after its read-only git
/// discovery, and tests inject changed files through this seam without git.
pub fn Build_With_Changed(
	Root: &Path,

	Request: &Request,

	Changed: Vec<String>,
) -> Result<Plan, String> {
	let Explicit = Request.Explicit();

	if !Explicit {
		let Reason = String::from(
			"full matrix requested: no --Changed, --Affected, --Owner or --Generator filter",
		);

		return Ok(Full_Plan(Mode::Full, Vec::new(), Vec::new(), &[Reason]));
	}

	let Owner_Names: Vec<&str> =
		::GeneratorRegistry::Owner::Owners::Fn().iter().map(|Each| Each.Name).collect();

	for Name in &Request.Owners {
		if !Owner_Names.iter().any(|Each| *Each == Name.as_str()) {
			return Err(format!(
				"unknown owner '{Name}'; known: {}",
				Owner_Names.join(", ")
			));
		}
	}

	let Entries = Entries();

	for Name in &Request.Generators {
		if !Entries
			.iter()
			.any(|Each| Each.ID == Name.as_str() || Each.Alias == Name.as_str())
		{
			return Err(format!(
				"unknown generator '{Name}'; expected a Registry::Generators, Registry::Derivations or Registry::Other_Artifacts id"
			));
		}
	}

	let mut Requested_Shards: Vec<String> = Vec::new();

	for Name in &Request.Shards {
		let Canonical = crate::Validate::Shard::Normalize(Name)?;

		if !Requested_Shards.contains(&Canonical) {
			Requested_Shards.push(Canonical);
		}
	}

	let Shard_Order = crate::Validate::Shard::Names();

	Requested_Shards
		.sort_by_key(|Each| Shard_Order.iter().position(|Name| Name == Each));

	let mut Changed_Set: BBTreeSet<String> = BBTreeSet::new();

	for File in Changed {
		let Relative = Relative_Input(Root, &File);

		if !Relative.is_empty() {
			Changed_Set.insert(Relative);
		}
	}

	for File in &Request.Affected {
		let Relative = Relative_Input(Root, File);

		if !Relative.is_empty() {
			Changed_Set.insert(Relative);
		}
	}

	let Changed: Vec<String> = Changed_Set.iter().cloned().collect();

	let Rows = ::VerificationMatrix::Registry::Rows();

	let Declared = Declarations();

	let Validator_Shards: BBTreeMap<String, Vec<String>> =
		crate::Registry::Validators::Fn()
			.iter()
			.map(|Each| {
				(
					Each.Name.to_string(),
					crate::Validate::Shard::Of_Inputs(Each.Inputs),
				)
			})
			.collect();

	let Gate_Shards: BBTreeMap<String, Vec<String>> =
		Gate_Order(Rows, &Entries)
			.into_iter()
			.map(|Name| {
				let Shards = crate::Validate::Shard::Of_Gate(&Name);

				(Name, Shards)
			})
			.collect();

	let Row_Shards: BBTreeMap<String, Vec<String>> = Rows
		.iter()
		.map(|Row| (Row.ID.to_string(), crate::Validate::Shard::Of_Row(Row)))
		.collect();

	let Entry_Shards: BBTreeMap<String, Vec<String>> = Entries
		.iter()
		.map(|Entry| {
			(
				Entry.ID.to_string(),
				crate::Validate::Shard::Of_Entry(
					Entry.Inputs,
					Entry.Outputs,
					Entry.Source,
				),
			)
		})
		.collect();

	let mut Acc = Accum::default();

	let mut Unmapped: Vec<String> = Vec::new();

	let Ledger_Outputs = crate::Validate::Incremental::All_Ledger_Outputs();

	for File in &Changed_Set {
		let mut Hit = false;

		for Owner in ::GeneratorRegistry::Owner::Owners::Fn() {
			if Path_Matches(File, Owner.Root) {
				Acc.Owners
					.entry(Owner.Name.to_string())
					.or_default()
					.insert(File.clone());
			}
		}

		for Shard in crate::Validate::Shard::Of_Path(File) {
			Hit = true;

			let Reason =
				format!("changed file {File} affects knowledge shard {Shard}");

			Select_Shard(&mut Acc, &Shard, Reason.clone());

			Expand_Shard(
				&mut Acc,
				&Shard,
				&Reason,
				&Validator_Shards,
				&Gate_Shards,
				&Row_Shards,
				Rows,
			);
		}

		for Row in Rows {
			let mut Row_Hits: Vec<String> = Vec::new();

			if Row_Source_Matches(Row, File) {
				Row_Hits.push(format!(
					"changed file {File} matches matrix row {} source {}",
					Row.ID, Row.Source
				));
			}

			for Test in Row.Unit_Tests {
				if Path_Matches(File, Test.Path) {
					Row_Hits.push(format!(
						"changed file {File} matches matrix row {} unit test {}#{}",
						Row.ID, Test.Path, Test.Name
					));
				}
			}

			for Test in Row.Vitest_Tests {
				if Path_Matches(File, Test.Path) {
					Row_Hits.push(format!(
						"changed file {File} matches matrix row {} vitest test {}#{}",
						Row.ID, Test.Path, Test.Name
					));
				}
			}

			for Control in Row.Negative_Controls {
				if let Some((Path, Name)) = Control.Reference.split_once('#') {
					if Path_Matches(File, Path) {
						Row_Hits.push(format!(
							"changed file {File} matches matrix row {} negative control {Path}#{Name}",

							Row.ID
						));
					}
				}
			}

			for Evidence in Row.Evidence {
				if !Evidence.Path.contains('<')
					&& Path_Matches(File, Evidence.Path)
				{
					Row_Hits.push(format!(
						"changed file {File} matches matrix row {} evidence {}",
						Row.ID, Evidence.Path
					));
				}
			}

			for Probe in Row.Packaged_Probes {
				for Evidence in Probe.Evidence {
					if !Evidence.Path.contains('<')
						&& Path_Matches(File, Evidence.Path)
					{
						Row_Hits.push(format!(
							"changed file {File} matches matrix row {} probe evidence {}",
							Row.ID, Evidence.Path
						));
					}
				}
			}

			if !Row_Hits.is_empty() {
				Hit = true;

				for Reason in Row_Hits {
					Select_Row(&mut Acc, Row, Reason);
				}
			}
		}

		if File == Builtin_Source {
			Hit = true;

			for ID in ::Scenario::Builtin::Identifiers() {
				Select_Scenario(
					&mut Acc,
					ID,
					format!(
						"changed file {File} owns the embedded scenario definitions"
					),
				);
			}

			for Row in Rows {
				if Row.Packaged_Probes.iter().any(|Probe| {
					::Scenario::Builtin::Identifiers()
						.iter()
						.any(|ID| *ID == Probe.Scenario)
				}) {
					Select_Row(
						&mut Acc,
						Row,
						format!(
							"changed file {File} owns the scenario definitions declared by matrix row {}",
							Row.ID
						),
					);
				}
			}
		}

		if let Some(ID) = Definition_Scenario(Root, File) {
			Hit = true;

			Select_Scenario(
				&mut Acc,
				&ID,
				format!(
					"changed file {File} is the definition of scenario {ID}"
				),
			);

			for Row in Rows {
				let Declares = Row
					.Packaged_Probes
					.iter()
					.any(|Probe| Probe.Scenario == ID.as_str())
					|| Row.Negative_Controls.iter().any(|Control| {
						Control.Kind == Control_Kind::Scenario
							&& Control.Reference == ID.as_str()
					});

				if Declares {
					Select_Row(
						&mut Acc,
						Row,
						format!(
							"changed file {File} defines scenario {ID} declared by matrix row {}",
							Row.ID
						),
					);
				}
			}
		}

		for Entry in &Entries {
			if let Some(How) = Entry_File_Match(Entry, File) {
				Hit = true;

				Select_Entry(
					&mut Acc,
					Entry,
					format!(
						"changed file {File} matches {} {} {How}",
						Entry.Kind.Label(),
						Entry.ID
					),
				);
			}
		}

		for Declaration in &Declared {
			if Declaration_Matches_File(Declaration.Input, File) {
				Hit = true;

				let Kind = Declaration_Kind(Declaration);

				Add_Declaration(
					&mut Acc,
					Declaration,
					format!(
						"changed file {File} matches {Kind} {} declared {} input {}",
						Declaration.Name,
						Declaration.Input.Kind.Label(),
						Declaration.Input.Value
					),
				);
			}
		}

		if Ledger_Outputs.iter().any(|Output| Output_Matches(Output, File)) {
			Hit = true;

			for Check_Name in
				["GenerationProvenanceCheck", "TypeScriptValidity"]
			{
				Add(
					&mut Acc.Gates,
					Check_Name,
					format!(
						"changed file {File} matches a generation-ledger output"
					),
				);
			}
		}

		if !Hit {
			Unmapped.push(File.clone());
		}
	}

	if !Unmapped.is_empty() {
		Unmapped.sort();

		let Reasons: Vec<String> = match Unmapped.len() {
			1 => {
				vec![format!(
					"full-matrix fallback: changed file {} has no matrix row, generator, ledger or scenario mapping",
					Unmapped[0]
				)]
			},

			Count => {
				vec![format!(
					"full-matrix fallback: {Count} changed files are unmapped (see unmapped)"
				)]
			},
		};

		let mut Plan =
			Full_Plan(Mode::Full_Fallback, Changed, Unmapped.clone(), &Reasons);

		Plan.Notes.push(format!(
			"{} changed file(s) are unmapped; the full matrix is selected instead of guessing",

			Unmapped.len()
		));

		return Ok(Plan);
	}

	for Name in &Request.Owners {
		let Some(Owner) = ::GeneratorRegistry::Owner::Owners::Fn()
			.iter()
			.find(|Each| Each.Name == Name.as_str())
		else {
			continue;
		};

		for Row in Rows {
			let Owns = Path_Matches(Row_Source_Path(Row), Owner.Root)
				|| Row
					.Unit_Tests
					.iter()
					.any(|Test| Path_Matches(Test.Path, Owner.Root))
				|| Row
					.Vitest_Tests
					.iter()
					.any(|Test| Path_Matches(Test.Path, Owner.Root));

			if Owns {
				Select_Row(
					&mut Acc,
					Row,
					format!("owner {Name} owns matrix row {}", Row.ID),
				);
			}
		}

		for Entry in &Entries {
			if Entry.Owner == Name.as_str()
				|| Path_Matches(Entry.Source, Owner.Root)
			{
				Select_Entry(
					&mut Acc,
					Entry,
					format!(
						"owner {Name} owns {} {}",
						Entry.Kind.Label(),
						Entry.ID
					),
				);
			}
		}

		if Owner.Root == "Element/Maintain" {
			for ID in ::Scenario::Builtin::Identifiers() {
				Select_Scenario(
					&mut Acc,
					ID,
					format!("owner {Name} owns built-in scenario {ID}"),
				);
			}
		}

		for Declaration in &Declared {
			if Declaration_Matches_Owner(Declaration.Input, Owner) {
				let Kind = Declaration_Kind(Declaration);

				Add_Declaration(
					&mut Acc,
					Declaration,
					format!(
						"owner {Name} matches {Kind} {} declared {} input {}",
						Declaration.Name,
						Declaration.Input.Kind.Label(),
						Declaration.Input.Value
					),
				);
			}
		}
	}

	for Name in &Request.Generators {
		for Entry in &Entries {
			if Entry.ID == Name.as_str() || Entry.Alias == Name.as_str() {
				Select_Entry(
					&mut Acc,
					Entry,
					format!(
						"{} {} selected explicitly",
						Entry.Kind.Label(),
						Entry.ID
					),
				);

				if !Entry.Outputs.is_empty() {
					Add(
						&mut Acc.Gates,
						"GenerationProvenanceCheck",
						format!(
							"{} {} owns generated outputs",
							Entry.Kind.Label(),
							Entry.ID
						),
					);

					if Entry.Outputs.iter().any(|Output| {
						Output.ends_with(".ts") || Output.contains("Generated")
					}) {
						Add(
							&mut Acc.Gates,
							"TypeScriptValidity",
							format!(
								"{} {} owns generated TypeScript outputs",
								Entry.Kind.Label(),
								Entry.ID
							),
						);
					}
				}
			}
		}
	}

	for Shard in &Requested_Shards {
		let Reason = format!("knowledge shard {Shard} selected explicitly");

		Select_Shard(&mut Acc, Shard, Reason.clone());

		Expand_Shard(
			&mut Acc,
			Shard,
			&Reason,
			&Validator_Shards,
			&Gate_Shards,
			&Row_Shards,
			Rows,
		);
	}

	if Changed.is_empty()
		&& Request.Affected.is_empty()
		&& Request.Owners.is_empty()
		&& Request.Generators.is_empty()
		&& Request.Shards.is_empty()
	{
		return Ok(Unchanged_Plan(Changed));
	}

	let mut Changed_Any = true;

	let mut Iterations = 0usize;

	while Changed_Any && Iterations < 16 {
		Changed_Any = false;

		Iterations += 1;

		let Selected_Rows: Vec<Row> = Rows
			.iter()
			.filter(|Row| Acc.Rows.contains_key(Row.ID))
			.copied()
			.collect();

		for Row in &Selected_Rows {
			if Expand_Row(&mut Acc, Row) {
				Changed_Any = true;
			}
		}

		let Selected_Validators: Vec<String> =
			Acc.Validators.keys().cloned().collect();

		for Validator in &Selected_Validators {
			for Row in Rows {
				if Row.Structural_Gates.iter().any(|Gate| {
					Gate.Kind == Gate_Kind::Validator
						&& Gate.Name == Validator.as_str()
				}) && !Acc.Rows.contains_key(Row.ID)
				{
					Acc.Rows.insert(
						Row.ID.to_string(),
						BBTreeSet::from([format!(
							"validator {Validator} is mapped by matrix row {}",
							Row.ID
						)]),
					);

					Changed_Any = true;
				}
			}
		}

		let Selected_Gates: Vec<String> = Acc.Gates.keys().cloned().collect();

		for Gate_Name in &Selected_Gates {
			for Row in Rows {
				if Row.Structural_Gates.iter().any(|Gate| {
					Gate.Kind == Gate_Kind::Gate
						&& Gate.Name == Gate_Name.as_str()
				}) && !Acc.Rows.contains_key(Row.ID)
				{
					Acc.Rows.insert(
						Row.ID.to_string(),
						BBTreeSet::from([format!(
							"gate {Gate_Name} is mapped by matrix row {}",
							Row.ID
						)]),
					);

					Changed_Any = true;
				}
			}
		}

		let Selected_Entries: Vec<Entry> = Entries
			.iter()
			.filter(|Entry| Acc.Generators.contains_key(Entry.ID))
			.copied()
			.collect();

		for Entry in &Selected_Entries {
			if !Entry.Gate.is_empty() {
				if Is_Validator(Entry.Gate) {
					if Add(
						&mut Acc.Validators,
						Entry.Gate,
						format!(
							"{} {} gate {} resolves to validator {}",
							Entry.Kind.Label(),
							Entry.ID,
							Entry.Gate,
							Entry.Gate
						),
					) {
						Changed_Any = true;
					}
				} else if Add(
					&mut Acc.Gates,
					Entry.Gate,
					format!(
						"{} {} gate {} resolves to gate {}",
						Entry.Kind.Label(),
						Entry.ID,
						Entry.Gate,
						Entry.Gate
					),
				) {
					Changed_Any = true;
				}
			}

			for Row in Rows {
				let Source = Row_Source_Path(Row);

				if Source_Matches(Entry.Source, Source)
					|| Entry
						.Inputs
						.iter()
						.any(|Input| Input_Matches(Input, Source))
				{
					if !Acc.Rows.contains_key(Row.ID) {
						Acc.Rows.insert(
							Row.ID.to_string(),
							BBTreeSet::from([format!(
								"{} {} owns matrix row {} source {}",
								Entry.Kind.Label(),
								Entry.ID,
								Row.ID,
								Row.Source
							)]),
						);

						Changed_Any = true;
					}
				}
			}

			for Other in &Entries {
				if Other.ID == Entry.ID {
					continue;
				}

				if Other.Inputs.iter().any(|Input| {
					Entry
						.Outputs
						.iter()
						.any(|Output| Selector_Matches(Output, Input))
				}) && !Acc.Generators.contains_key(Other.ID)
				{
					Acc.Generators.insert(
						Other.ID.to_string(),
						BBTreeSet::from([format!(
							"{} {} consumes output of {}",
							Other.Kind.Label(),
							Other.ID,
							Entry.ID
						)]),
					);

					Changed_Any = true;
				}
			}

			for Declaration in &Declared {
				if Declaration_Matches_Entry(Declaration.Input, Entry) {
					let Kind = Declaration_Kind(Declaration);

					if Add_Declaration(
						&mut Acc,
						Declaration,
						format!(
							"{} {} matches {Kind} {} declared {} input {}",
							Entry.Kind.Label(),
							Entry.ID,
							Declaration.Name,
							Declaration.Input.Kind.Label(),
							Declaration.Input.Value
						),
					) {
						Changed_Any = true;
					}
				}
			}

			if let Some(Shards) = Entry_Shards.get(Entry.ID) {
				for Shard in Shards {
					let Reason = format!(
						"{} {} touches knowledge shard {Shard}",
						Entry.Kind.Label(),
						Entry.ID
					);

					Select_Shard(&mut Acc, Shard, Reason.clone());

					if Expand_Shard(
						&mut Acc,
						Shard,
						&Reason,
						&Validator_Shards,
						&Gate_Shards,
						&Row_Shards,
						Rows,
					) {
						Changed_Any = true;
					}
				}
			}
		}
	}

	Ok(Finalize(Mode::Selected, Changed, Vec::new(), Acc))
}

fn Unchanged_Plan(Changed: Vec<String>) -> Plan {
	Plan {
		Mode: Mode::Unchanged,

		Changed,

		Unmapped: Vec::new(),

		Owners: Vec::new(),

		Rows: Vec::new(),

		Generators: Vec::new(),

		Validators: Vec::new(),

		Gates: Vec::new(),

		Unit_Tests: Vec::new(),

		Vitest_Tests: Vec::new(),

		Scenarios: Vec::new(),

		Probes: Vec::new(),

		Shards: Vec::new(),

		Notes: vec![String::from(
			"no changed files were found; no validator is impacted",
		)],
	}
}

fn Full_Plan(
	Mode: Mode,

	Changed: Vec<String>,

	Unmapped: Vec<String>,

	Reasons: &[String],
) -> Plan {
	let Rows = ::VerificationMatrix::Registry::Rows();

	let Entries = Entries();

	let mut Acc = Accum::default();

	for Row in Rows {
		for Reason in Reasons {
			Select_Row(&mut Acc, Row, Reason.clone());
		}
	}

	for Validator in crate::Registry::Validators::Fn() {
		for Reason in Reasons {
			Add(&mut Acc.Validators, Validator.Name, Reason.clone());
		}
	}

	for Entry in &Entries {
		for Reason in Reasons {
			Add(&mut Acc.Generators, Entry.ID, Reason.clone());

			if !Entry.Gate.is_empty() {
				if Is_Validator(Entry.Gate) {
					Add(&mut Acc.Validators, Entry.Gate, Reason.clone());
				} else {
					Add(&mut Acc.Gates, Entry.Gate, Reason.clone());
				}
			}
		}
	}

	for Check in crate::Gate::Checks::All() {
		for Reason in Reasons {
			Add(&mut Acc.Gates, Check.Name, Reason.clone());
		}
	}

	for Gate in crate::Registry::Derivation::Gates::Fn() {
		for Reason in Reasons {
			Add(&mut Acc.Gates, Gate.Name, Reason.clone());
		}
	}

	for ID in ::Scenario::Builtin::Identifiers() {
		for Reason in Reasons {
			Add(&mut Acc.Scenarios, ID, Reason.clone());
		}
	}

	for Shard in crate::Validate::Shard::Names() {
		for Reason in Reasons {
			Add(&mut Acc.Shards, &Shard, Reason.clone());
		}
	}

	Finalize(Mode, Changed, Unmapped, Acc)
}

fn Finalize(
	Mode: Mode,

	Changed: Vec<String>,

	Unmapped: Vec<String>,

	Acc: Accum,
) -> Plan {
	let Rows = ::VerificationMatrix::Registry::Rows();

	let Entries = Entries();

	let mut Out = Plan {
		Mode,

		Changed,

		Unmapped,

		Owners: Vec::new(),

		Rows: Vec::new(),

		Generators: Vec::new(),

		Validators: Vec::new(),

		Gates: Vec::new(),

		Unit_Tests: Vec::new(),

		Vitest_Tests: Vec::new(),

		Scenarios: Vec::new(),

		Probes: Vec::new(),

		Shards: Vec::new(),

		Notes: Acc.Notes.into_iter().collect(),
	};

	for Owner in ::GeneratorRegistry::Owner::Owners::Fn() {
		if let Some(Files) = Acc.Owners.get(Owner.Name) {
			Out.Owners.push(Owner_Hit {
				Name: Owner.Name.to_string(),

				Files: Files.iter().cloned().collect(),
			});
		}
	}

	for Shard in crate::Validate::Shard::Names() {
		if let Some(Reasons) = Acc.Shards.get(&Shard) {
			Out.Shards.push(Selected {
				Name: Shard,

				Reasons: Reasons.iter().cloned().collect(),
			});
		}
	}

	for Row in Rows {
		if let Some(Reasons) = Acc.Rows.get(Row.ID) {
			Out.Rows.push(Selected {
				Name: Row.ID.to_string(),

				Reasons: Reasons.iter().cloned().collect(),
			});
		}
	}

	let mut Emitted_Generators: BBTreeSet<String> = BBTreeSet::new();

	for Entry in &Entries {
		if !Emitted_Generators.insert(Entry.ID.to_string()) {
			continue;
		}

		if let Some(Reasons) = Acc.Generators.get(Entry.ID) {
			Out.Generators.push(Selected {
				Name: Entry.ID.to_string(),

				Reasons: Reasons.iter().cloned().collect(),
			});
		}
	}

	for Validator in crate::Registry::Validators::Fn() {
		if let Some(Reasons) = Acc.Validators.get(Validator.Name) {
			Out.Validators.push(Selected {
				Name: Validator.Name.to_string(),

				Reasons: Reasons.iter().cloned().collect(),
			});
		}
	}

	for Gate in Gate_Order(Rows, &Entries) {
		if let Some(Reasons) = Acc.Gates.get(&Gate) {
			Out.Gates.push(Selected {
				Name: Gate,

				Reasons: Reasons.iter().cloned().collect(),
			});
		}
	}

	for Anchor in Anchor_Order(Rows, true) {
		if let Some(Reasons) = Acc.Unit_Tests.get(&Anchor) {
			Out.Unit_Tests.push(Selected {
				Name: Anchor,

				Reasons: Reasons.iter().cloned().collect(),
			});
		}
	}

	for Anchor in Anchor_Order(Rows, false) {
		if let Some(Reasons) = Acc.Vitest_Tests.get(&Anchor) {
			Out.Vitest_Tests.push(Selected {
				Name: Anchor,

				Reasons: Reasons.iter().cloned().collect(),
			});
		}
	}

	for ID in ::Scenario::Builtin::Identifiers() {
		if let Some(Reasons) = Acc.Scenarios.get(ID) {
			Out.Scenarios.push(Selected {
				Name: ID.to_string(),

				Reasons: Reasons.iter().cloned().collect(),
			});
		}
	}

	for Probe in Probe_Order(Rows) {
		if let Some(Reasons) = Acc.Probes.get(&Probe) {
			Out.Probes.push(Selected {
				Name: Probe,

				Reasons: Reasons.iter().cloned().collect(),
			});
		}
	}

	// Any selection that the declared orders do not enumerate (defensive:
	// metadata drift) is appended sorted so a selected check is never dropped.
	let Known_Gates: Vec<String> = Gate_Order(Rows, &Entries);

	for (Name, Reasons) in &Acc.Gates {
		if !Known_Gates.iter().any(|Each| Each == Name) {
			Out.Gates.push(Selected {
				Name: Name.clone(),

				Reasons: Reasons.iter().cloned().collect(),
			});
		}
	}

	let Known_Unit: Vec<String> = Anchor_Order(Rows, true);

	for (Name, Reasons) in &Acc.Unit_Tests {
		if !Known_Unit.iter().any(|Each| Each == Name) {
			Out.Unit_Tests.push(Selected {
				Name: Name.clone(),

				Reasons: Reasons.iter().cloned().collect(),
			});
		}
	}

	let Known_Vitest: Vec<String> = Anchor_Order(Rows, false);

	for (Name, Reasons) in &Acc.Vitest_Tests {
		if !Known_Vitest.iter().any(|Each| Each == Name) {
			Out.Vitest_Tests.push(Selected {
				Name: Name.clone(),

				Reasons: Reasons.iter().cloned().collect(),
			});
		}
	}

	let Known_Probes: Vec<String> = Probe_Order(Rows);

	for (Name, Reasons) in &Acc.Probes {
		if !Known_Probes.iter().any(|Each| Each == Name) {
			Out.Probes.push(Selected {
				Name: Name.clone(),

				Reasons: Reasons.iter().cloned().collect(),
			});
		}
	}

	Out
}

fn Gate_Order(Rows: &[Row], Entries: &[Entry]) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	let mut Push = |Name: &str| {
		if !Name.is_empty() && !Out.iter().any(|Each| Each == Name) {
			Out.push(Name.to_string());
		}
	};

	for Row in Rows {
		for Gate in Row.Structural_Gates {
			if Gate.Kind == Gate_Kind::Gate {
				Push(Gate.Name);
			}
		}
	}

	for Entry in Entries {
		if !Entry.Gate.is_empty() && !Is_Validator(Entry.Gate) {
			Push(Entry.Gate);
		}
	}

	for Gate in crate::Registry::Derivation::Gates::Fn() {
		Push(Gate.Name);
	}

	for Gate in ::VerificationMatrix::Registry::Gate_Inputs() {
		Push(Gate.Name);
	}

	for Check in crate::Gate::Checks::All() {
		Push(Check.Name);
	}

	Out
}

fn Anchor_Order(Rows: &[Row], Unit: bool) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	let mut Push = |Name: String| {
		if !Name.is_empty() && !Out.iter().any(|Each| Each == &Name) {
			Out.push(Name);
		}
	};

	for Row in Rows {
		if Unit {
			for Test in Row.Unit_Tests {
				Push(format!("{}#{}", Test.Path, Test.Name));
			}
		} else {
			for Test in Row.Vitest_Tests {
				Push(format!("{}#{}", Test.Path, Test.Name));
			}
		}

		for Control in Row.Negative_Controls {
			if (Unit && Control.Kind == Control_Kind::Unit_Test)
				|| (!Unit && Control.Kind == Control_Kind::Vitest_Test)
			{
				Push(Control.Reference.to_string());
			}
		}

		for Probe in Row.Packaged_Probes {
			for Control in Probe.Negative_Controls {
				if (Unit && Control.Kind == Control_Kind::Unit_Test)
					|| (!Unit && Control.Kind == Control_Kind::Vitest_Test)
				{
					Push(Control.Reference.to_string());
				}
			}
		}
	}

	Out
}

fn Probe_Order(Rows: &[Row]) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	for Row in Rows {
		for Probe in Row.Packaged_Probes {
			let Key = format!("{}#{}", Probe.Scenario, Probe.Token);

			if !Out.iter().any(|Each| Each == &Key) {
				Out.push(Key);
			}
		}
	}

	Out
}

fn Is_Validator(Name: &str) -> bool {
	crate::Registry::Validators::Fn().iter().any(|Each| Each.Name == Name)
}

fn Select_Row(Acc: &mut Accum, Row: &Row, Reason: String) {
	Acc.Rows.entry(Row.ID.to_string()).or_default().insert(Reason);

	Expand_Row(Acc, Row);
}

fn Expand_Row(Acc: &mut Accum, Row: &Row) -> bool {
	let mut New = false;

	for Gate in Row.Structural_Gates {
		match Gate.Kind {
			Gate_Kind::Validator => {
				New |= Add(
					&mut Acc.Validators,
					Gate.Name,
					format!("declared by matrix row {}", Row.ID),
				);
			},

			Gate_Kind::Gate => {
				New |= Add(
					&mut Acc.Gates,
					Gate.Name,
					format!("declared by matrix row {}", Row.ID),
				);
			},
		}
	}

	for Test in Row.Unit_Tests {
		New |= Add(
			&mut Acc.Unit_Tests,
			&format!("{}#{}", Test.Path, Test.Name),
			format!("declared by matrix row {}", Row.ID),
		);
	}

	for Test in Row.Vitest_Tests {
		New |= Add(
			&mut Acc.Vitest_Tests,
			&format!("{}#{}", Test.Path, Test.Name),
			format!("declared by matrix row {}", Row.ID),
		);
	}

	for Probe in Row.Packaged_Probes {
		New |= Add(
			&mut Acc.Probes,
			&format!("{}#{}", Probe.Scenario, Probe.Token),
			format!("declared by matrix row {}", Row.ID),
		);

		New |= Add(
			&mut Acc.Scenarios,
			Probe.Scenario,
			format!("packaged probe declared by matrix row {}", Row.ID),
		);

		for Control in Probe.Negative_Controls {
			New |= Expand_Control(Acc, Row, Control);
		}
	}

	for Control in Row.Negative_Controls {
		New |= Expand_Control(Acc, Row, Control);
	}

	New
}

fn Expand_Control(
	Acc: &mut Accum,

	Row: &Row,

	Control: &Negative_Control,
) -> bool {
	let Reason = format!("negative control declared by matrix row {}", Row.ID);

	match Control.Kind {
		Control_Kind::Scenario => {
			Add(&mut Acc.Scenarios, Control.Reference, Reason)
		},

		Control_Kind::Unit_Test => {
			Add(&mut Acc.Unit_Tests, Control.Reference, Reason)
		},

		Control_Kind::Vitest_Test => {
			Add(&mut Acc.Vitest_Tests, Control.Reference, Reason)
		},
	}
}

fn Select_Entry(Acc: &mut Accum, Entry: &Entry, Reason: String) {
	Add(&mut Acc.Generators, Entry.ID, Reason);
}

fn Select_Scenario(Acc: &mut Accum, ID: &str, Reason: String) {
	Add(&mut Acc.Scenarios, ID, Reason);
}

fn Row_Source_Path(Row: &Row) -> &str {
	Row.Source.split('#').next().unwrap_or("")
}

pub(crate) fn Row_Source_Matches(Row: &Row, File: &str) -> bool {
	let Source = Row_Source_Path(Row);

	if Source.is_empty() {
		return false;
	}

	if Path_Matches(File, Source) {
		return true;
	}

	match Source.strip_suffix(".rs") {
		Some(Directory) => Path_Matches(File, Directory),

		None => false,
	}
}

fn Entry_File_Match(Entry: &Entry, File: &str) -> Option<String> {
	if Source_Matches(Entry.Source, File) {
		return Some(format!("source {}", Entry.Source));
	}

	for Input in Entry.Inputs {
		if Input_Matches(Input, File) {
			return Some(format!("input {Input}"));
		}
	}

	for Output in Entry.Outputs {
		if Output_Matches(Output, File) {
			return Some(format!("output {Output}"));
		}
	}

	None
}

pub(crate) fn Source_Matches(Source: &str, File: &str) -> bool {
	if Source.is_empty() {
		return false;
	}

	if Path_Matches(File, Source) {
		return true;
	}

	match Source.strip_suffix(".rs") {
		Some(Directory) => Path_Matches(File, Directory),

		None => false,
	}
}

pub(crate) fn Input_Matches(Input: &str, File: &str) -> bool {
	let Text = Input.trim();

	if Text.is_empty()
		|| Text.contains(' ')
		|| Text.contains("::")
		|| Text.contains('#')
	{
		return false;
	}

	if Text.contains('*') || Text.contains('?') {
		return Glob_Matches(Text, File);
	}

	if !Text.contains('/') && !Text.contains('.') {
		return false;
	}

	Path_Matches(File, Text)
}

pub(crate) fn Output_Matches(Output: &str, File: &str) -> bool {
	let Path = Output.split('#').next().unwrap_or("").trim();

	if Path.is_empty()
		|| Path.starts_with("Target/")
		|| Path.contains(' ')
		|| Path.contains("::")
	{
		return false;
	}

	Path_Matches(File, Path)
}

pub(crate) fn Selector_Matches(Output: &str, Input: &str) -> bool {
	let Output = Output.trim();

	let Input = Input.trim();

	if Output.is_empty() || Input.is_empty() {
		return false;
	}

	if Output == Input {
		return true;
	}

	let (Output_Path, Output_Row) = match Output.split_once('#') {
		Some((Path, Row)) => (Path, Some(Row)),

		None => (Output, None),
	};

	let (Input_Path, Input_Row) = match Input.split_once('#') {
		Some((Path, Row)) => (Path, Some(Row)),

		None => (Input, None),
	};

	match (Output_Row, Input_Row) {
		(Some(Output_Row), Some(Input_Row)) => {
			return Output_Path == Input_Path && Output_Row == Input_Row;
		},

		(None, Some(_)) => return false,

		_ => {},
	}

	if Input.contains('*') || Input.contains('?') {
		return Glob_Matches(Input_Path, Output_Path);
	}

	if Output_Path == Input_Path {
		return true;
	}

	Path_Matches(Output_Path, Input_Path)
}

fn Glob_Matches(Pattern: &str, Path: &str) -> bool {
	let Pattern_Chars: Vec<char> = Pattern.chars().collect();

	let Path_Chars: Vec<char> = Path.chars().collect();

	Glob_Here(&Pattern_Chars, &Path_Chars)
}

fn Glob_Here(Pattern: &[char], Path: &[char]) -> bool {
	if Pattern.is_empty() {
		return Path.is_empty();
	}

	if Pattern.len() >= 2 && Pattern[0] == '*' && Pattern[1] == '*' {
		let mut Index = 2usize;

		while Index < Pattern.len() && Pattern[Index] == '*' {
			Index += 1;
		}

		for Skip in 0..=Path.len() {
			if Glob_Here(&Pattern[Index..], &Path[Skip..]) {
				return true;
			}
		}

		return false;
	}

	if Pattern[0] == '*' {
		for Skip in 0..=Path.len() {
			if Skip > 0 && Path[Skip - 1] == '/' {
				break;
			}

			if Glob_Here(&Pattern[1..], &Path[Skip..]) {
				return true;
			}
		}

		return false;
	}

	if Path.is_empty() {
		return false;
	}

	if Pattern[0] == '?' {
		return Path[0] != '/' && Glob_Here(&Pattern[1..], &Path[1..]);
	}

	Pattern[0] == Path[0] && Glob_Here(&Pattern[1..], &Path[1..])
}

/// Normalize a path to forward slashes without a leading `./` or trailing `/`.
pub fn Normalize(Text: &str) -> String {
	let mut Out = Hosted::Path::Slash::Fn(Text.trim());

	while Out.starts_with("./") {
		Out = Out[2..].to_string();
	}

	while Out.len() > 1 && Out.ends_with('/') {
		Out.pop();
	}

	Out
}

/// Resolve one `--Affected` path to a Land-root-relative normalized path.
pub fn Relative_Input(Root: &Path, Text: &str) -> String {
	let Normal = Normalize(Text);

	let Candidate = Path::new(&Normal);

	match Hosted::Path::Relative::Fn(Root, Candidate) {
		Some(Relative) => Normalize(&Relative),

		None => Normal,
	}
}

/// Whether `File` equals `Target`, is under it, or is a directory containing
/// it.
pub(crate) fn Path_Matches(File: &str, Target: &str) -> bool {
	let File = File.trim_end_matches('/');

	let Target = Target.trim_end_matches('/');

	if File.is_empty() || Target.is_empty() {
		return false;
	}

	File == Target
		|| File.starts_with(&format!("{Target}/"))
		|| Target.starts_with(&format!("{File}/"))
}

fn Definition_Scenario(Root: &Path, File: &str) -> Option<String> {
	if !File.starts_with(Definition_Prefix) || !File.ends_with(".toml") {
		return None;
	}

	let Text = Hosted::Scan::File::Text(&Root.join(File)).ok()?;

	let Definition = ::Scenario::Schema::Parse(&Text).ok()?;

	let ID = Definition.ID;

	if ::Scenario::Builtin::Identifiers()
		.iter()
		.any(|Each| *Each == ID.as_str())
	{
		Some(ID)
	} else {
		None
	}
}

/// Parse one `git status --porcelain` line into changed paths (both sides of a
/// rename or copy).
pub fn Parse_Porcelain(Line: &str) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	if Line.len() < 4 {
		return Out;
	}

	let Status = &Line[..2];

	let mut Body = Line[3..].trim();

	if Body.is_empty() {
		return Out;
	}

	if Body.starts_with('"') && Body.ends_with('"') && Body.len() >= 2 {
		Body = &Body[1..Body.len() - 1];
	}

	if Status.contains('R') || Status.contains('C') {
		if let Some((Old, New)) = Body.rsplit_once(" -> ") {
			Out.push(Normalize(Old));

			Out.push(Normalize(New));

			return Out;
		}
	}

	Out.push(Normalize(Body));

	Out
}

fn Collect_Repositories(
	Directory: &Path,

	Prefix: &str,

	Out: &mut Vec<(PathBuf, String)>,
) {
	Out.push((Directory.to_path_buf(), Prefix.to_string()));

	let Ok(Text) = Hosted::Scan::File::Text(&Directory.join(".gitmodules"))
	else {
		return;
	};

	let mut Submodules: Vec<String> = Vec::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		let Some(Rest) = Trimmed.strip_prefix("path") else {
			continue;
		};

		let Some(Value) = Rest.trim_start().strip_prefix('=') else {
			continue;
		};

		let Path = Value.trim().to_string();

		if !Path.is_empty() && !Path.contains("..") {
			Submodules.push(Path);
		}
	}

	for Submodule in Submodules {
		let Next = Directory.join(&Submodule);

		if !Next.is_dir() {
			continue;
		}

		let Next_Prefix = match Prefix.is_empty() {
			true => format!("{Submodule}/"),

			false => format!("{Prefix}{Submodule}/"),
		};

		Collect_Repositories(&Next, &Next_Prefix, Out);
	}
}

/// Uncommitted working-tree changes in the Land root and every nested
/// submodule, Land-root-relative and sorted.
pub fn Changed_Files(Root: &Path) -> Result<Vec<String>, String> {
	let mut Repositories: Vec<(PathBuf, String)> = Vec::new();

	Collect_Repositories(Root, "", &mut Repositories);

	let Repo_Paths: BBTreeSet<String> = Repositories
		.iter()
		.map(|(_, Prefix)| Prefix.trim_end_matches('/').to_string())
		.filter(|Each| !Each.is_empty())
		.collect();

	let mut Files: BBTreeSet<String> = BBTreeSet::new();

	for (Directory, Prefix) in &Repositories {
		let Directory_Text = Directory.to_string_lossy().into_owned();

		let Done = ::Runtime::Command::Run::Fn(
			"git",
			&[
				"-c",
				"core.quotePath=false",
				"-C",
				&Directory_Text,
				"status",
				"--porcelain",
				"--untracked-files=all",
			],
			Root,
		)
		.map_err(|Error| format!("git status in {Directory_Text}: {Error}"))?;

		if Done.Code != 0 {
			return Err(format!(
				"git status in {Directory_Text} exited {}: {}",
				Done.Code,
				Done.Stderr.trim()
			));
		}

		for Line in Done.Stdout.lines() {
			for Path in Parse_Porcelain(Line) {
				if Path.is_empty() {
					continue;
				}

				let Relative = format!("{Prefix}{Path}");

				if Repo_Paths.contains(Relative.trim_end_matches('/')) {
					continue;
				}

				Files.insert(Relative);
			}
		}
	}

	Ok(Files.into_iter().collect())
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use ::GeneratorRegistry::Input::Input_Declaration::Struct as Input_Declaration;
use ::GeneratorRegistry::Input::Input_Kind::Enum as Input_Kind;
use ::VerificationMatrix::Model::{
	Control_Kind,
	Gate_Kind,
	Negative_Control,
	Row,
};
