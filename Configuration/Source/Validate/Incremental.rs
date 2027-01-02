//! # Validate::Incremental: shared verification outcome cache and digest identity
//!
//! ## Contract
//!
//! - One verification-outcome owner for Validate, Gate and every consumer that
//!   reuses a passing check: the cache lives in the existing
//!   `Hosted::Stage::Cache` manager (`Manager_Of(Root)`), never in a second
//!   ledger, store kind or JSON artifact.
//! - `Session`: memoized input digests for one run. `Row(Declared)` resolves
//!   one declared path through `Generator::Provenance::Digest::Declared::Input::Fn` (files,
//!   directories, globs and `Target/Knowledge.redb#<Section>` selectors);
//!   repeated declarations across checks are hashed once per run.
//! - `Input_Digest(Root, Inputs)` / `Owner_Digest(Root, Inputs)`: SHA-256 over
//!   the declared File/Digest inputs and over the declared Owner roots
//!   (`Registry::Owners` roots), respectively, through
//!   `Generator::Provenance::Digest::Declared::Input::Fn` and `Hosted::Stage::Digest_Parts`.
//!   A symbolic declaration (a non-path env/name input) is not cacheable and
//!   returns an error so the caller always runs the check body.
//! - `Generator_Digest(Stage, Name, Inputs)`: semantic generator identity from
//!   the stage, slot name and the ordered declaration kinds and values;
//!   `Configuration_Digest(Stage, Name, Configuration)` folds the stage,
//!   schema, slot name and caller options through
//!   `Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn` (which also folds
//!   the relevant `LAND_*` environment).
//! - `Identity(Root, Stage, Name, Inputs, Configuration)`: one
//!   `Hosted::Stage::Cache::Identity` whose namespace is `Namespace_Of(Stage)`,
//!   whose generator is the semantic generator digest, whose input is the
//!   combined input+owner digest and whose configuration is the configuration
//!   digest. `Identity_From_Digests` is the same constructor for callers whose
//!   semantic digests are produced by their own owner (Regenerate stages,
//!   Provenance checks).
//! - `Related_Inputs(Name)` / `Related_Outputs(Name)` /
//!   `Declared_Inputs_With_Outputs(Name, Inputs)`: the plain path-like declared
//!   inputs and plain outputs of every generation-ledger row whose `Gate` is
//!   `Name` are added to the cache identity inputs, so a check that verifies a
//!   generated artifact or its generator's inputs never hits a stale pass after
//!   either changes. Selection already maps those paths to the ledger row and
//!   its gate; the cache key shares the same ledger owner instead of
//!   duplicating paths.
//! - `Pass_Output(Stage, Name)` / `Outcome_Digest(Stage, Name)`: the single
//!   virtual pass-outcome row (`derivation:Verification.<Stage>.<Name>#Output`,
//!   already classified virtual by `Hosted::Stage::Cache`) recording the
//!   canonical pass digest. `Probe` returns `Hit` only when the marker identity
//!   matches and the recorded row equals the expected pass outcome; `Record`
//!   writes the marker only for a passing outcome. A failed outcome is never
//!   recorded, so a cache hit is always a prior pass on the exact same input,
//!   owner, generator and configuration digests.
//! - `Probe_Outcome` / `Record_Outcome`: digest-level pass-outcome probe and
//!   record for stages whose owner computes the semantic digests.
//! - `Probe_Report` / `Record_Report` / `Read_Report` / `Encode_Report` /
//!   `Decode_Report`: exact validator report replay. The canonical JSON payload
//!   is stored as a verified `Hosted::Stage::Cache::Store_Object` content
//!   object and recorded as one virtual report row; a hit replays the exact
//!   rows a fresh run produced, never a synthesized summary. The report marker
//!   references the report object through `Hosted::Stage::Cache` content
//!   collection so the object stays alive while the marker survives, and
//!   `Prune` heals a missing or corrupt report object by evicting its marker.
//! - `Run_Validator`: the one cached validator runner shared by `Validate::Run`
//!   and `Validate::Proactor::Run_Registry`; it probes a passing report, runs
//!   the existing `Checker.Run` on a miss, records only `Report::Ok(Strict)`
//!   outcomes and bypasses the cache when `Update_Baseline` is set.
//! - `Verdict` / `Run_Outcome(Root, Stage, Name, Identity, Cached, Body)`: the
//!   one shared probe/body/record path for pass outcomes used by Gate,
//!   `Test::Impact` and every content-addressed check: a hit replays a prior
//!   pass without calling `Body`, a miss or uncached run calls `Body`, only a
//!   passing outcome is recorded, and the canonical cache status, reason, input
//!   digest and pass-outcome digest are returned. `Content_Digest(Root, Label,
//!   Path)` is the one validated `Provenance::Digest::Declared::Input::Fn` wrapper for
//!   content-addressed checks (test files, owner trees, tsconfig projects).
//! - `Outcomes(Root) -> Vec<Outcome_Row>`: the one read-only shared ledger view
//!   over `Hosted::Stage::Cache::Manager_Of(Root)` entries whose marker carries
//!   the `land.verification-outcome/1` schema, across Validate, Gate, Test,
//!   Regenerate and Provenance stages, sorted by stage/name/namespace. It is a
//!   projection of the existing ledger, never a second cache or store kind.
//!   `Scenario::Cache` two-output pass+report rows are included (probed and
//!   report-object verified through `Scenario::Cache::Decode_Current`: PASS
//!   verdict and summary verdict plus a report scenario reference matching
//!   `scenario:<ID>`) and pruned/corrupt-checked by the same GC owner.
//! - `Prune(Root, Stage, Keep: Option<&[String]>, Max_Entries) ->
//!   Prune_Report`: bounded GC over the shared ledger for one stage namespace
//!   (every `Verification_Namespaces` entry when `Stage` is empty). It evicts
//!   corrupt or invalid markers, report rows whose report object is missing or
//!   corrupt, slots outside `Keep` when supplied and oldest rows over
//!   `Max_Entries` (`0` = no cap), through
//!   `Hosted::Stage::Cache::Collect_With_Dead` and the shared object sweep;
//!   valid stage markers of other output classes (for example
//!   `gate:<Name>#Outcome` sections) stay with their owner. `Prune_Report`
//!   reports scanned/kept/pruned/corrupt/failed entries and reclaimed bytes,
//!   consumed cross-owner `Invalidated` counts and per-namespace `Namespaces`
//!   rows (`Prune_Namespace_Row`: namespace, stage, scanned, kept, pruned,
//!   corrupt, failed, with failed counting intended victims still present after
//!   collection), and one `Maintain.Verify.CachePrune` stage record is emitted.
//!   It never records a pass outcome and never fails a caller.
//!   `Prune_With_Dead(.., Extra)` is the same pass with an owner-supplied
//!   dead-row predicate (used by `Test::Cache` for removed test-suite paths) so
//!   every consumer shares one collection policy, count and reclaimed-byte
//!   computation. `Prune_Except(.., Excluded)` / `Prune_With_Dead_Except(..)`
//!   exclude the listed namespaces (`Gate_Owned_Namespaces` for Gate-owned
//!   slots, `Validate_Owned_Namespaces` for Validate-owned slots and
//!   `Generic_Prune_Excluded_Namespaces` for both) so a caller's generic pass
//!   never duplicates `Gate::Incremental`'s targeted prune or
//!   `Validate::Prune_Ledger`'s validate/certificate pass. `Last_Prune()` /
//!   `Last_Invalidated()` expose the process-local last completed prune
//!   snapshot and pending invalidation count; `Clear_Last_Prune()` clears only
//!   the snapshot and `Reset_Prune_State()` clears both for test isolation.
//! - `Invalidate(Root, Stage, Name) -> usize` / `Invalidate_Stage(Root, Stage)
//!   -> usize` / `Invalidate_Generator(Root, Stage, Name, Generator) -> usize`:
//!   cross-owner invalidation hooks for a removed or changed slot, a stage
//!   family whose owner or configuration changed (empty `Stage` = every
//!   verification namespace) and one slot recorded under a stale semantic
//!   generator identity. `Invalidate` and `Invalidate_Generator` heal corrupt
//!   slot entries (undecodable, foreign schema, empty outputs or an
//!   `Output_Digest` not matching the recorded rows) and leave valid stage
//!   markers of other output classes alone. All invalidation hooks
//!   (`Invalidate`, `Invalidate_Stage`, `Invalidate_Generator`,
//!   `Invalidate_Cross_Owner`) and every prune entry are no-ops inside
//!   `Bypass_Scope` (`Bypass_Active`): they clear only the process-local
//!   `Last_Prune` snapshot and preserve pending invalidation counts, so
//!   full/release runs never mutate the verification ledger.
//! - `Cross_Owner_Changed(Changed)` / `Invalidate_Cross_Owner(Root, Changed) ->
//!   usize`: normalize changed paths and, when any Registry, Ownership,
//!   WorkspaceTopology, Template, Configuration or workspace/package config
//!   input changed, evict all verification outcome entries; unrelated paths
//!   return zero. Scan-cache invalidation stays with
//!   `Validate::Impact::Cross::Invalidate_Scan_Cache`.
//! - `Verification_Namespaces` / `Namespace_For_Stage(Stage)`: the one list of
//!   namespaces holding verification outcome rows and the stage-to-namespace
//!   mapping shared with `Test::Cache` and other consumers.
//! - `MUST NOT` weaken a check: an uncacheable identity, a disabled cache
//!   (`LAND_REACTOR_BUILD` off), a missing or corrupt report object, a changed
//!   input/owner/generator/configuration digest or a failed outcome always runs
//!   the existing check body.
//!
//! ## Limits
//!
//! - Hashing declared directories and globs walks every matching file; the
//!   cache trades that walk for skipping the far more expensive check body and
//!   is bounded by the declared inputs only.
//! - A marker is advisory local state in the shared stage cache; its identity
//!   fields and pass row are verified on every probe, and an altered marker or
//!   corrupt object is a miss.
//! - The cache stores only pass outcomes; a check that fails always re-runs.

// Thread-local bypass depth used by `--Full` / `--Release`: while active,
// shared verification probes are `Cache_Disabled` misses and records are
// skipped, so nested certificate/validator/gate checks never reuse a pass.
// Pool owners capture `Bypass_Active()` before dispatch and call
// `Bypass_Scope::Inherit` on each worker so the bypass also covers rayon work
// closures that spawn nested verification checks.
std::thread_local! {
	static BYPASS_DEPTH:std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// RAII guard entering the full/release cache-bypass scope.
pub struct Bypass_Guard;

impl Drop for Bypass_Guard {
	fn drop(&mut self) {
		BYPASS_DEPTH.with(|Depth| Depth.set(Depth.get().saturating_sub(1)));
	}
}

/// Enter the full/release cache-bypass scope on this thread.
pub struct Bypass_Scope;

impl Bypass_Scope {
	/// Enter the bypass scope; the returned guard leaves it on drop.
	pub fn Enter() -> Bypass_Guard {
		BYPASS_DEPTH.with(|Depth| Depth.set(Depth.get().saturating_add(1)));

		Bypass_Guard
	}

	/// Enter a worker-local bypass scope when the spawning thread captured
	/// `Outer == true`. Pool work closures capture `Bypass_Active()` before
	/// dispatch and call this on each worker so full/release bypass is
	/// inherited across rayon workers (the thread-local scope is not propagated
	/// by the pool itself) while normal cached runs stay untouched.
	pub fn Inherit(Outer: bool) -> Option<Bypass_Guard> {
		match Outer {
			true => Some(Self::Enter()),

			false => None,
		}
	}
}

/// Whether the current thread is inside a full/release cache-bypass scope.
pub fn Bypass_Active() -> bool { BYPASS_DEPTH.with(|Depth| Depth.get() > 0) }

/// Schema tag folded into every verification identity and outcome digest;
/// owned by `Hosted::Stage::Cache::Verification`.
pub const Schema: &str = Hosted::Stage::Cache::Verification::Schema;

/// Namespace for validator pass outcomes.
pub const Namespace_Validate: &str = "maintain-validate";

/// Namespace for Gate check pass outcomes.
pub const Namespace_Gate: &str = "maintain-gate";

/// Stage id of validator outcomes.
pub const Stage_Validate: &str = "Maintain.Validate";

/// Stage id of Gate check outcomes.
pub const Stage_Gate: &str = "Maintain.Gate";

/// The namespace for one semantic stage id: `Maintain.Validate` maps to
/// `maintain-validate`, `Regenerate` to `maintain-regenerate`; unknown stages
/// sanitize to a safe lowercase identifier.
pub fn Namespace_Of(Stage: &str) -> String {
	let Raw = Stage.strip_prefix("Maintain.").unwrap_or(Stage);

	let mut Out = String::from("maintain-");

	for Character in Raw.chars() {
		if Character.is_ascii_alphanumeric() {
			Out.push(Character.to_ascii_lowercase());
		} else if matches!(Character, '-' | '_' | '.') {
			Out.push('-');
		}
	}

	while Out.ends_with('-') {
		Out.pop();
	}

	if Out == "maintain-" {
		Out.push_str("verification");
	}

	if Out.len() > 128 {
		Out.truncate(128);
	}

	Out
}

/// The virtual stage-cache row location of one pass outcome.
pub fn Outcome_At(Stage: &str, Name: &str) -> String {
	Hosted::Stage::Cache::Verification::Outcome_At(Stage, Name)
}

/// Canonical pass-outcome digest for `Stage`/`Name`.
pub fn Outcome_Digest(Stage: &str, Name: &str) -> String {
	Hosted::Stage::Cache::Verification::Outcome_Digest(Stage, Name)
}

/// The single recorded pass-outcome row for `Stage`/`Name`.
pub fn Pass_Output(Stage: &str, Name: &str) -> Hosted::Stage::Cache::Output {
	Hosted::Stage::Cache::Verification::Pass_Output(Stage, Name)
}

/// Resolve one declaration to the declared path/digest selector or owner root.
fn Resolve(Input: &Input_Declaration) -> Result<&'static str, String> {
	match Input.Kind {
		Input_Kind::File | Input_Kind::Digest => Ok(Input.Value),

		Input_Kind::Owner => {
			::GeneratorRegistry::Owner::Owners::Fn()
				.iter()
				.find(|Each| Each.Name == Input.Value)
				.map(|Each| Each.Root)
				.ok_or_else(|| {
					format!("unknown owner `{}` in declared input", Input.Value)
				})
		},
	}
}

/// One run's memoized declared-input digests.
pub struct Session {
	Root: std::path::PathBuf,

	Rows: std::sync::Mutex<
		BBTreeMap<&'static str, Hosted::Certificate::DigestRow>,
	>,
}

impl Session {
	/// Start one session over `Root`.
	pub fn New(Root: &std::path::Path) -> Self {
		Session {
			Root: Root.to_path_buf(),

			Rows: std::sync::Mutex::new(BBTreeMap::new()),
		}
	}

	/// The root this session reads.
	pub fn Root(&self) -> &std::path::Path { &self.Root }

	/// One declared path/digest row, memoized for the session.
	pub fn Row(
		&self,

		Declared: &'static str,
	) -> Hosted::Certificate::DigestRow {
		{
			let Guard =
				self.Rows.lock().unwrap_or_else(|Each| Each.into_inner());

			if let Some(Found) = Guard.get(Declared).cloned() {
				return Found;
			}
		}

		let Row = ::Generator::Provenance::Digest::Declared::Input::Fn(&self.Root, Declared);

		let mut Guard =
			self.Rows.lock().unwrap_or_else(|Each| Each.into_inner());

		Guard.insert(Declared, Row.clone());

		Row
	}

	/// Digest over every File and Digest declaration; an Owner declaration is
	/// covered by `Owner_Digest`. A symbolic declaration is refused.
	pub fn Input_Digest(
		&self,

		Inputs: &[Input_Declaration],
	) -> Result<String, String> {
		let mut Parts: Vec<String> =
			vec![String::from("land.verification-input/1"), Schema.to_string()];

		for Input in Inputs {
			if Input.Kind == Input_Kind::Owner {
				continue;
			}

			let Path = Resolve(Input)?;

			let Row = self.Row(Path);

			if Row.Kind == "Symbolic" {
				return Err(format!(
					"symbolic input `{}` cannot be fingerprinted",
					Input.Value
				));
			}

			Parts.push(format!(
				"{}\t{}\t{}\t{}\t{}",
				Input.Kind.Label(),
				Path,
				Row.Kind,
				Row.SHA256,
				Row.Bytes
			));
		}

		let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

		Ok(Hosted::Stage::Digest_Parts(&Refs))
	}

	/// Digest over every Owner declaration's root tree.
	pub fn Owner_Digest(
		&self,

		Inputs: &[Input_Declaration],
	) -> Result<String, String> {
		let mut Parts: Vec<String> =
			vec![String::from("land.verification-owner/1"), Schema.to_string()];

		for Input in Inputs {
			if Input.Kind != Input_Kind::Owner {
				continue;
			}

			let Path = Resolve(Input)?;

			let Row = self.Row(Path);

			Parts.push(format!(
				"owner\t{}\t{}\t{}\t{}\t{}",
				Input.Value, Path, Row.Kind, Row.SHA256, Row.Bytes
			));
		}

		let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

		Ok(Hosted::Stage::Digest_Parts(&Refs))
	}

	/// Build the cache identity for one declared check.
	pub fn Identity(
		&self,

		Namespace: &str,

		Stage: &str,

		Name: &str,

		Inputs: &[Input_Declaration],

		Configuration: &[(&str, &str)],
	) -> Result<Hosted::Stage::Cache::Identity, String> {
		let Augmented = Declared_Inputs_With_Outputs(Name, Inputs);

		let Input = self.Input_Digest(&Augmented)?;

		let Owner = self.Owner_Digest(&Augmented)?;

		let Generator = Generator_Digest(Stage, Name, &Augmented);

		let Config = Configuration_Digest(Stage, Name, Configuration);

		Identity_From_Digests(
			Namespace, Stage, Name, &Input, &Owner, &Generator, &Config,
		)
	}

	/// Probe the pass outcome of one identity.
	pub fn Probe(
		&self,

		Identity: &Hosted::Stage::Cache::Identity,

		Stage: &str,

		Name: &str,
	) -> Hosted::Stage::Cache::Probe {
		Probe(&self.Root, Identity, Stage, Name)
	}

	/// Record a passing outcome for one identity.
	pub fn Record(
		&self,

		Identity: &Hosted::Stage::Cache::Identity,

		Stage: &str,

		Name: &str,
	) -> bool {
		Record(&self.Root, Identity, Stage, Name)
	}

	/// Probe an exact cached validator report.
	pub fn Probe_Report(
		&self,

		Identity: &Hosted::Stage::Cache::Identity,

		Stage: &str,

		Name: &str,
	) -> Hosted::Stage::Cache::Probe {
		Probe_Report(&self.Root, Identity, Stage, Name)
	}

	/// Read and decode the report of a report-cache hit.
	pub fn Read_Report(
		&self,

		Probe: &Hosted::Stage::Cache::Probe,
	) -> Option<::ValidateModel::Report::Report> {
		Read_Report(&self.Root, Probe)
	}

	/// Record an exact passing validator report.
	pub fn Record_Report(
		&self,

		Identity: &Hosted::Stage::Cache::Identity,

		Stage: &str,

		Name: &str,

		Report: &::ValidateModel::Report::Report,
	) -> bool {
		Record_Report(&self.Root, Identity, Stage, Name, Report)
	}
}

/// The plain path-like declared inputs of every generation-ledger row whose
/// `Gate` is `Name`, in registry order and without duplicates. Annotated
/// inputs are cleaned the same way `Generator::Provenance::Digest::Declared::Clean::Fn`
/// cleans them; symbolic names, env values and `::`/space-only prose entries
/// are skipped so they cannot make the digest uncacheable.
pub fn Related_Inputs(Name: &str) -> Vec<&'static str> {
	let mut Out: Vec<&'static str> = Vec::new();

	let mut Push = |Input: &'static str| {
		let Text = Input.trim();

		let Path = match Text.find(" (") {
			Some(At) => Text[..At].trim(),

			None => Text,
		};

		if Path.is_empty()
			|| Text.contains("::")
			|| (Path.contains(' ') && !Path.contains('/'))
			|| (!Path.contains('/') && !Path.contains('.'))
			|| Out.iter().any(|Each| *Each == Input)
		{
			return;
		}

		Out.push(Input);
	};

	for Each in ::GeneratorRegistry::Generator::Generators::Fn() {
		if Each.Gate == Name {
			for Input in Each.Inputs {
				Push(Input);
			}
		}
	}

	for Each in ::GeneratorRegistry::Derivation::Derivations::Fn() {
		if Each.Ledger.Gate == Name {
			for Input in Each.Ledger.Inputs {
				Push(Input);
			}
		}
	}

	for Each in ::GeneratorRegistry::Artifact::Other_Artifacts::Fn() {
		if Each.Ledger.Gate == Name {
			for Input in Each.Ledger.Inputs {
				Push(Input);
			}
		}
	}

	Out
}

/// The plain file/directory/glob outputs of every generation-ledger row whose
/// `Gate` is `Name`, in registry order and without duplicates. Output
/// selectors (`path#Section`) and `Target/` build-only outputs are skipped.
pub fn Related_Outputs(Name: &str) -> Vec<&'static str> {
	let mut Out: Vec<&'static str> = Vec::new();

	let mut Push = |Output: &'static str| {
		let Path = Output.split('#').next().unwrap_or("").trim();

		if Path.is_empty()
			|| Output.contains('#')
			|| Path.starts_with("Target/")
			|| Out.iter().any(|Each| *Each == Output)
		{
			return;
		}

		Out.push(Output);
	};

	for Each in ::GeneratorRegistry::Generator::Generators::Fn() {
		if Each.Gate == Name {
			for Output in Each.Outputs {
				Push(Output);
			}
		}
	}

	for Each in ::GeneratorRegistry::Derivation::Derivations::Fn() {
		if Each.Ledger.Gate == Name {
			for Output in Each.Ledger.Outputs {
				Push(Output);
			}
		}
	}

	for Each in ::GeneratorRegistry::Artifact::Other_Artifacts::Fn() {
		if Each.Ledger.Gate == Name {
			for Output in Each.Ledger.Outputs {
				Push(Output);
			}
		}
	}

	Out
}

/// Every plain file/directory/glob output of every generation-ledger row, in
/// registry order and without duplicates. Used by the all-output freshness
/// checks (`GenerationProvenanceCheck`, `TypeScriptValidity`) so their cache
/// identity covers every ledger output regardless of which generator owns it.
pub fn All_Ledger_Outputs() -> Vec<&'static str> {
	let mut Out: Vec<&'static str> = Vec::new();

	let mut Push = |Output: &'static str| {
		let Path = Output.split('#').next().unwrap_or("").trim();

		if Path.is_empty()
			|| Output.contains('#')
			|| Path.starts_with("Target/")
			|| Out.iter().any(|Each| *Each == Output)
		{
			return;
		}

		Out.push(Output);
	};

	for Each in ::GeneratorRegistry::Generator::Generators::Fn() {
		for Output in Each.Outputs {
			Push(Output);
		}
	}

	for Each in ::GeneratorRegistry::Derivation::Derivations::Fn() {
		for Output in Each.Ledger.Outputs {
			Push(Output);
		}
	}

	for Each in ::GeneratorRegistry::Artifact::Other_Artifacts::Fn() {
		for Output in Each.Ledger.Outputs {
			Push(Output);
		}
	}

	Out
}

/// The declared inputs of one check plus every plain output of the ledger rows
/// whose `Gate` is `Name`.
pub fn Declared_Inputs_With_Outputs(
	Name: &str,

	Inputs: &[Input_Declaration],
) -> Vec<Input_Declaration> {
	let mut Out: Vec<Input_Declaration> = Inputs.to_vec();

	for Related in Related_Inputs(Name).into_iter().chain(Related_Outputs(Name))
	{
		if !Out
			.iter()
			.any(|Each| Each.Kind == Input_Kind::File && Each.Value == Related)
		{
			Out.push(Input_Declaration {
				Kind: Input_Kind::File,
				Value: Related,
			});
		}
	}

	Out
}

/// SHA-256 over the declared File/Digest inputs of one check.
pub fn Input_Digest(
	Root: &std::path::Path,

	Inputs: &[Input_Declaration],
) -> Result<String, String> {
	Session::New(Root).Input_Digest(Inputs)
}

/// SHA-256 over the declared Owner roots of one check.
pub fn Owner_Digest(
	Root: &std::path::Path,

	Inputs: &[Input_Declaration],
) -> Result<String, String> {
	Session::New(Root).Owner_Digest(Inputs)
}

/// Semantic generator identity of one declared check.
pub fn Generator_Digest(
	Stage: &str,

	Name: &str,

	Inputs: &[Input_Declaration],
) -> String {
	let mut Parts: Vec<String> = vec![
		String::from("land.verification-generator/1"),
		Schema.to_string(),
		Stage.to_string(),
		Name.to_string(),
	];

	for Input in Inputs {
		Parts.push(format!("{}\t{}", Input.Kind.Label(), Input.Value));
	}

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Stage::Digest_Parts(&Refs)
}

/// Semantic configuration identity of one declared check.
pub fn Configuration_Digest(
	Stage: &str,

	Name: &str,

	Configuration: &[(&str, &str)],
) -> String {
	let mut Pairs: Vec<(&str, &str)> =
		vec![("stage", Stage), ("schema", Schema), ("name", Name)];

	Pairs.extend_from_slice(Configuration);

	::Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn(&Pairs)
}

/// Build one cache identity from explicit semantic digests.
pub fn Identity_From_Digests(
	Namespace: &str,

	Stage: &str,

	Name: &str,

	Input: &str,

	Owner: &str,

	Generator: &str,

	Configuration: &str,
) -> Result<Hosted::Stage::Cache::Identity, String> {
	if Input.is_empty()
		|| Owner.is_empty()
		|| Generator.is_empty()
		|| Configuration.is_empty()
	{
		return Err(format!(
			"incomplete verification identity for {Stage}/{Name}"
		));
	}

	let Combined = Hosted::Stage::Digest_Parts(&[
		"land.verification-identity/1",
		Schema,
		Input,
		Owner,
	]);

	let Identity =
		Hosted::Stage::Cache::Identity::New(Namespace, Name, Generator)
			.With_Input(&Combined)
			.With_Configuration(Configuration);

	if !Identity.Valid() {
		return Err(format!(
			"invalid verification identity for {Stage}/{Name}"
		));
	}

	Ok(Identity)
}

/// Build one cache identity from declared inputs.
pub fn Identity(
	Root: &std::path::Path,

	Stage: &str,

	Name: &str,

	Inputs: &[Input_Declaration],

	Configuration: &[(&str, &str)],
) -> Result<Hosted::Stage::Cache::Identity, String> {
	Session::New(Root).Identity(
		&Namespace_Of(Stage),
		Stage,
		Name,
		Inputs,
		Configuration,
	)
}

/// Reject a hit whose decoded marker records a `Stage` different from the
/// caller's verification stage. `Stage` is part of the ledger classification
/// and GC routing, so a stage-tampered marker must miss and re-run instead of
/// being replayed while Outcomes/Prune classify it differently.
fn Stage_Matched(
	Decision: Hosted::Stage::Cache::Probe,

	Stage: &str,
) -> Hosted::Stage::Cache::Probe {
	if Decision.Is_Hit()
		&& Decision.Marker().is_some_and(|Marker| Marker.Stage != Stage)
	{
		return Hosted::Stage::Cache::Probe::Miss {
			Cache: Hosted::Stage::Cache_Status::Miss,

			Why: Hosted::Stage::Why_Rebuilt::Output_Changed,
		};
	}

	Decision
}

/// Probe the pass outcome of one identity; a hit requires the marker identity
/// to match, its recorded Stage to equal `Stage`, and its single recorded row
/// to equal the canonical pass row.
pub fn Probe(
	Root: &std::path::Path,

	Identity: &Hosted::Stage::Cache::Identity,

	Stage: &str,

	Name: &str,
) -> Hosted::Stage::Cache::Probe {
	if Bypass_Active() {
		return Hosted::Stage::Cache::Probe::Miss {
			Cache: Hosted::Stage::Cache_Status::Uncached,

			Why: Hosted::Stage::Why_Rebuilt::Cache_Disabled,
		};
	}

	let Expected = Pass_Output(Stage, Name);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	Stage_Matched(
		Hosted::Stage::Cache::Probe(&Manager, Identity, |Outputs| {
			if Outputs.len() == 1
				&& Outputs[0].At == Expected.At
				&& Outputs[0].Digest == Expected.Digest
			{
				Hosted::Stage::Cache::Output_State::Current
			} else if Outputs.is_empty() {
				Hosted::Stage::Cache::Output_State::Missing
			} else {
				Hosted::Stage::Cache::Output_State::Changed
			}
		}),
		Stage,
	)
}

/// Record a passing outcome for one identity in the shared stage cache.
pub fn Record(
	Root: &std::path::Path,

	Identity: &Hosted::Stage::Cache::Identity,

	Stage: &str,

	Name: &str,
) -> bool {
	if Bypass_Active() {
		return false;
	}

	let Outputs = vec![Pass_Output(Stage, Name)];

	let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

	let Marker = Hosted::Stage::Cache::Marker::New(
		Stage,
		Identity,
		&Output_Digest,
		Outputs,
	);

	Hosted::Stage::Cache::Record(
		&Hosted::Stage::Cache::Manager_Of(Root),
		Root,
		Identity,
		&Marker,
	)
}

/// Probe one pass outcome from explicit semantic digests; returns whether the
/// exact outcome is already a verified hit.
pub fn Probe_Outcome(
	Root: &std::path::Path,

	Stage: &str,

	Name: &str,

	Input: &str,

	Owner: &str,

	Generator: &str,

	Configuration: &str,
) -> bool {
	let Ok(Identity) = Identity_From_Digests(
		&Namespace_Of(Stage),
		Stage,
		Name,
		Input,
		Owner,
		Generator,
		Configuration,
	) else {
		return false;
	};

	Probe(Root, &Identity, Stage, Name).Is_Hit()
}

/// Record one pass outcome from explicit semantic digests; returns whether the
/// marker was written.
pub fn Record_Outcome(
	Root: &std::path::Path,

	Stage: &str,

	Name: &str,

	Input: &str,

	Owner: &str,

	Generator: &str,

	Configuration: &str,
) -> bool {
	let Ok(Identity) = Identity_From_Digests(
		&Namespace_Of(Stage),
		Stage,
		Name,
		Input,
		Owner,
		Generator,
		Configuration,
	) else {
		return false;
	};

	Record(Root, &Identity, Stage, Name)
}

/// The virtual stage-cache row location of one cached validator report.
pub fn Report_At(Stage: &str, Name: &str) -> String {
	Hosted::Derivation::Output_Identity_At(&format!(
		"VerificationReport.{Stage}.{Name}"
	))
}

/// Encode one validator report canonically for content-addressed replay.
pub fn Encode_Report(Report: &::ValidateModel::Report::Report) -> Vec<u8> {
	let Rows: Vec<serde_json::Value> = Report
		.Results
		.iter()
		.map(|Each| {
			serde_json::json!({
				"check": Each.Check,
				"detail": Each.Detail,
				"level": Each.Level.As_Str(),
			})
		})
		.collect();

	serde_json::to_vec(&serde_json::json!({
		"name": Report.Name,
		"results": Rows,
	}))
	.unwrap_or_default()
}

/// Decode one cached validator report; `None` when the payload is malformed.
pub fn Decode_Report(Bytes: &[u8]) -> Option<::ValidateModel::Report::Report> {
	use ::ValidateModel::Report::{
		Level,
		Report as Report_Model,
		Result as Result_Row,
	};

	let Value: serde_json::Value = serde_json::from_slice(Bytes).ok()?;

	let Name = Value.get("name")?.as_str()?.to_string();

	let Rows = Value.get("results")?.as_array()?;

	let mut Results: Vec<Result_Row> = Vec::with_capacity(Rows.len());

	for Row in Rows {
		let Level = match Row.get("level")?.as_str()? {
			"error" => Level::Error,

			"warning" => Level::Warning,

			"info" => Level::Info,

			"pass" => Level::Pass,

			_ => return None,
		};

		Results.push(Result_Row {
			Check: Row.get("check")?.as_str()?.to_string(),

			Detail: Row.get("detail")?.as_str()?.to_string(),

			Level,
		});
	}

	Some(Report_Model { Name, Results })
}

/// Probe an exact cached validator report; the marker Stage must equal `Stage`
/// and the recorded object must exist and verify against its digest.
pub fn Probe_Report(
	Root: &std::path::Path,

	Identity: &Hosted::Stage::Cache::Identity,

	Stage: &str,

	Name: &str,
) -> Hosted::Stage::Cache::Probe {
	if Bypass_Active() {
		return Hosted::Stage::Cache::Probe::Miss {
			Cache: Hosted::Stage::Cache_Status::Uncached,

			Why: Hosted::Stage::Why_Rebuilt::Cache_Disabled,
		};
	}

	let Expected = Report_At(Stage, Name);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	Stage_Matched(
		Hosted::Stage::Cache::Probe(&Manager, Identity, |Outputs| {
			if Outputs.len() != 1 {
				return match Outputs.is_empty() {
					true => Hosted::Stage::Cache::Output_State::Missing,

					false => Hosted::Stage::Cache::Output_State::Changed,
				};
			}

			let Each = &Outputs[0];

			if Each.At != Expected {
				return Hosted::Stage::Cache::Output_State::Changed;
			}

			match Hosted::Stage::Cache::Read_Object(&Manager, &Each.Digest) {
				Some(Bytes)
					if Hosted::Digest::Bytes::Fn(&Bytes) == Each.Digest =>
				{
					Hosted::Stage::Cache::Output_State::Current
				},

				_ => Hosted::Stage::Cache::Output_State::Missing,
			}
		}),
		Stage,
	)
}

/// Record one passing validator report (no `Error` rows) as a verified content
/// object plus one virtual report row; a failed report is never recorded.
pub fn Record_Report(
	Root: &std::path::Path,

	Identity: &Hosted::Stage::Cache::Identity,

	Stage: &str,

	Name: &str,

	Report: &::ValidateModel::Report::Report,
) -> bool {
	if Bypass_Active() || !Report.Ok(false) {
		return false;
	}

	let Bytes = Encode_Report(Report);

	if Bytes.is_empty() {
		return false;
	}

	let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	if !Hosted::Stage::Cache::Store_Object(&Manager, &Digest, &Bytes) {
		return false;
	}

	let Outputs = vec![Hosted::Stage::Cache::Output {
		At: Report_At(Stage, Name),

		Digest,
	}];

	let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

	let Marker = Hosted::Stage::Cache::Marker::New(
		Stage,
		Identity,
		&Output_Digest,
		Outputs,
	);

	Hosted::Stage::Cache::Record(&Manager, Root, Identity, &Marker)
}

/// Read and decode the report of a report-cache hit.
pub fn Read_Report(
	Root: &std::path::Path,

	Probe: &Hosted::Stage::Cache::Probe,
) -> Option<::ValidateModel::Report::Report> {
	let Marker = Probe.Marker()?;

	if Marker.Outputs.len() != 1 {
		return None;
	}

	let Bytes = Hosted::Stage::Cache::Read_Object(
		&Hosted::Stage::Cache::Manager_Of(Root),
		&Marker.Outputs[0].Digest,
	)?;

	Decode_Report(&Bytes)
}

/// The run-affecting options of one validation run, as canonical
/// `(name, value)` configuration pairs.
pub fn Validator_Configuration(
	Options: &::ValidateModel::Options::ValidateModelOptionsRow,
) -> Vec<(&'static str, String)> {
	vec![
		("strict", Options.Strict.to_string()),
		("update_baseline", Options.Update_Baseline.to_string()),
		("directory", Options.Directory.clone().unwrap_or_default()),
		(
			"max_total_bytes",
			Options.Max_Total_Bytes.clone().unwrap_or_default(),
		),
		("max_file_bytes", Options.Max_File_Bytes.clone().unwrap_or_default()),
		("require", Options.Require.to_string()),
		("production", Options.Production.to_string()),
	]
}

/// Run one registered validator through the shared pass-outcome cache; the
/// existing `Checker.Run` body is called on every miss and never replaced.
pub fn Run_Validator(
	Session: &Session,

	Checker: &crate::Validate::Registry::Checker,

	Options: &::ValidateModel::Options::ValidateModelOptionsRow,
) -> ::ValidateModel::Report::Report {
	if Options.Update_Baseline
		|| Options.No_Cache
		|| Bypass_Active()
		|| !Hosted::Cache::Enabled::Fn()
	{
		let _Bypass = match Options.No_Cache && !Bypass_Active() {
			true => Some(Bypass_Scope::Enter()),

			false => None,
		};

		return (Checker.Run)(Options);
	}

	let Some(Row) = crate::Registry::Validators::Fn()
		.iter()
		.find(|Each| Each.Name == Checker.Name)
	else {
		return (Checker.Run)(Options);
	};

	if Row.Inputs.is_empty() {
		return (Checker.Run)(Options);
	}

	let Config = Validator_Configuration(Options);

	let Config_Refs: Vec<(&str, &str)> =
		Config.iter().map(|(Name, Value)| (*Name, Value.as_str())).collect();

	let Ok(Identity) = Session.Identity(
		Namespace_Validate,
		Stage_Validate,
		Checker.Name,
		Row.Inputs,
		&Config_Refs,
	) else {
		return (Checker.Run)(Options);
	};

	let Probe = Session.Probe_Report(&Identity, Stage_Validate, Checker.Name);

	if Probe.Is_Hit() {
		if let Some(Report) = Session.Read_Report(&Probe) {
			return Report;
		}
	}

	let Report = (Checker.Run)(Options);

	if Report.Ok(Options.Strict) {
		let _ = Session.Record_Report(
			&Identity,
			Stage_Validate,
			Checker.Name,
			&Report,
		);
	}

	Report
}

/// Canonical result of one shared verification outcome check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
	/// Outcome of the check body (a cache hit replays a prior pass).
	pub Result: Result<(), String>,

	/// Cache outcome (`Hit`, `Miss` or `Uncached`).
	pub Cache: Hosted::Stage::Cache_Status,

	/// Why the body ran or its outcome was reused.
	pub Why: Hosted::Stage::Why_Rebuilt,

	/// Input digest of the identity, when one was built.
	pub Input_Digest: Option<String>,

	/// Canonical pass-outcome digest, when the check passed.
	pub Output_Digest: Option<String>,

	/// Whether this run wrote a pass marker.
	pub Recorded: bool,
}

/// Probe, run and record one verification outcome through the shared pass
/// cache. A cache hit skips `Body`; a miss or uncached run calls `Body`; only
/// a passing outcome is recorded. Validate, Gate and Test::Impact all use this
/// one path so cache status, pass-only recording and output digests agree.
pub fn Run_Outcome<F>(
	Root: &std::path::Path,

	Stage: &str,

	Name: &str,

	Identity: Option<&Hosted::Stage::Cache::Identity>,

	Cached: bool,

	Body: F,
) -> Verdict
where
	F: FnOnce() -> Result<(), String>, {
	let Bypass = Bypass_Active();

	let Cached = Cached && !Bypass;

	if Cached {
		if let Some(Identity) = Identity {
			let Decision = Probe(Root, Identity, Stage, Name);

			if Decision.Is_Hit() {
				return Verdict {
					Result: Ok(()),

					Cache: Decision.Cache(),

					Why: Decision.Why(),

					Input_Digest: Some(Identity.Input_Digest.clone()),

					Output_Digest: Some(Hosted::Stage::Cache::Digest_Outputs(
						&[Pass_Output(Stage, Name)],
					)),

					Recorded: false,
				};
			}

			let (Cache, Why) = (Decision.Cache(), Decision.Why());

			let Result = Body();

			let Passed = Result.is_ok();

			let Recorded = match Passed {
				true => Record(Root, Identity, Stage, Name),

				false => false,
			};

			let Output_Digest = match Passed {
				true => {
					Some(Hosted::Stage::Cache::Digest_Outputs(&[Pass_Output(
						Stage, Name,
					)]))
				},

				false => None,
			};

			return Verdict {
				Result,

				Cache,

				Why,

				Input_Digest: Some(Identity.Input_Digest.clone()),

				Output_Digest,

				Recorded,
			};
		}
	}

	let Disabled = (Cached && !Hosted::Cache::Enabled::Fn()) || Bypass;

	let Result = Body();

	let Output_Digest = match Result.is_ok() {
		true => Some(Outcome_Digest(Stage, Name)),

		false => None,
	};

	Verdict {
		Result,

		Cache: Hosted::Stage::Cache_Status::Uncached,

		Why: match Disabled {
			true => Hosted::Stage::Why_Rebuilt::Cache_Disabled,

			false => Hosted::Stage::Why_Rebuilt::Always_Run,
		},

		Input_Digest: None,

		Output_Digest,

		Recorded: false,
	}
}

/// Validated digest row of one content-addressed check path; refuses symbolic
/// or missing declarations so callers always run uncacheable checks.
pub fn Content_Digest(
	Root: &std::path::Path,

	Label: &str,

	Path: &str,
) -> Result<Hosted::Certificate::DigestRow, String> {
	let Row = ::Generator::Provenance::Digest::Declared::Input::Fn(Root, Path);

	if Row.Kind == "Symbolic" || Row.Kind == "Missing" {
		return Err(format!(
			"{Label} `{Path}` cannot be fingerprinted ({})",
			Row.Kind
		));
	}

	Ok(Row)
}

/// One recorded verification outcome row in the shared ledger view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome_Row {
	/// Semantic stage id (`Maintain.Validate`, `Maintain.Gate`, ...).
	pub Stage: String,

	/// Cache slot name (validator, gate check, test suite, stage).
	pub Name: String,

	/// Cache namespace the marker lives in.
	pub Namespace: String,

	/// Semantic generator digest of the marker.
	pub Generator: String,

	/// Input digest of the marker identity.
	pub Input_Digest: String,

	/// Configuration digest of the marker identity.
	pub Configuration_Digest: String,

	/// Recorded output digest.
	pub Output_Digest: String,

	/// Whether the recorded outcome is current and reusable (probe hit).
	pub Passed: bool,

	/// Cache decision of the current probe (`Hit` when reusable).
	pub Cache: Hosted::Stage::Cache_Status,

	/// Rebuild reason of the current probe (`Current` when reusable).
	pub Why: Hosted::Stage::Why_Rebuilt,
}

impl Outcome_Row {
	/// Project one shared outcome row onto the canonical JSON object used by
	/// report extras and JSONL lines (stage/name/namespace/cache/why/digests).
	pub fn To_JSON(&self) -> serde_json::Value {
		serde_json::json!({
			"cache": self.Cache.As_Str(),
			"configuration_digest": self.Configuration_Digest,
			"generator": self.Generator,
			"input_digest": self.Input_Digest,
			"name": self.Name,
			"namespace": self.Namespace,
			"output_digest": self.Output_Digest,
			"passed": self.Passed,
			"stage": self.Stage,
			"why": self.Why.As_Str(),
		})
	}
}

/// Every recorded verification outcome in the shared `Hosted::Stage::Cache`
/// ledger, sorted by stage, name and namespace. Includes pass outcomes and
/// verified report rows of Validate, Gate, Test, Regenerate and Provenance
/// (any marker with the shared verification schema), including the two-output
/// `Scenario::Cache` pass+`ScenarioReport` rows; no second cache or store kind
/// is read.
pub fn Outcomes(Root: &std::path::Path) -> Vec<Outcome_Row> {
	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let mut Out: Vec<Outcome_Row> = Vec::new();

	for Entry in Manager.Entries() {
		let Ok(Marker) = serde_json::from_value::<Hosted::Stage::Cache::Marker>(
			Entry.Payload,
		) else {
			continue;
		};

		if Marker.Schema != Hosted::Stage::Cache::Schema {
			continue;
		}

		let Outputs_Valid = Marker_Shape_Valid(&Marker);

		let Expected = Pass_Output(&Marker.Stage, &Entry.Name);

		let Pass_Outcome = Marker.Outputs.len() == 1
			&& Marker.Outputs[0].At == Expected.At
			&& Marker.Outputs[0].Digest == Expected.Digest;

		let Report = Marker.Outputs.len() == 1
			&& Marker.Outputs[0].At == Report_At(&Marker.Stage, &Entry.Name)
			&& !Marker.Outputs[0].Digest.is_empty();

		let Scenario_Row = Is_Scenario_Row(&Marker, &Entry.Name);

		// Only verification pass rows and verified report rows (including the
		// scenario pass+report two-output row) belong to the shared
		// verification ledger view; other stage-cache slots are skipped.
		if !(Outputs_Valid && (Pass_Outcome || Report || Scenario_Row)) {
			continue;
		}

		let Identity = Hosted::Stage::Cache::Identity::New(
			&Entry.Namespace,
			&Entry.Name,
			&Marker.Generator,
		)
		.With_Input(&Marker.Input_Digest)
		.With_Configuration(&Marker.Configuration_Digest);

		if !Identity.Valid() {
			continue;
		}

		let Probe = match (Pass_Outcome, Scenario_Row) {
			(true, _) => Probe(Root, &Identity, &Marker.Stage, &Entry.Name),

			(false, true) => {
				Probe_Scenario(&Manager, &Identity, &Marker, &Entry.Name)
			},

			(false, false) => {
				Probe_Report(Root, &Identity, &Marker.Stage, &Entry.Name)
			},
		};

		Out.push(Outcome_Row {
			Stage: Marker.Stage.clone(),

			Name: Entry.Name.clone(),

			Namespace: Entry.Namespace.clone(),

			Generator: Marker.Generator.clone(),

			Input_Digest: Marker.Input_Digest.clone(),

			Configuration_Digest: Marker.Configuration_Digest.clone(),

			Output_Digest: Marker.Output_Digest.clone(),

			Passed: Probe.Is_Hit(),

			Cache: Probe.Cache(),

			Why: Probe.Why(),
		});
	}

	Out.sort_by(|Left, Right| {
		Left.Stage
			.cmp(&Right.Stage)
			.then_with(|| Left.Name.cmp(&Right.Name))
			.then_with(|| Left.Namespace.cmp(&Right.Namespace))
	});

	Out
}

/// The shared verification outcomes as one JSON object for report extras.
pub fn Outcomes_JSON(Root: &std::path::Path) -> serde_json::Value {
	let Rows = Outcomes(Root);

	serde_json::json!({
		"count": Rows.len(),
		"outcomes": Rows.iter().map(Outcome_Row::To_JSON).collect::<Vec<_>>(),
	})
}

/// The shared verification outcomes as canonical JSON lines (one object per
/// outcome row, the same JSONL convention as `Hosted::Stage::Render_Trace`).
pub fn Outcomes_JSONL(Root: &std::path::Path) -> String {
	let mut Out = String::new();

	for Row in Outcomes(Root) {
		if let Ok(Line) = serde_json::to_string(&Row.To_JSON()) {
			Out.push_str(&Line);

			Out.push('\n');
		}
	}

	Out
}

/// Cache reuse counts over the shared outcome ledger: total/passed/failed and
/// hit/repair/miss/skip/uncached counts overall and per stage. Delegates to the
/// single `Performance::Metrics::Savings::Cache::Fn` projection.
pub fn Cache_Savings(Root: &std::path::Path) -> serde_json::Value {
	let Report = crate::Performance::Metrics::Build::Fn(
		&crate::Performance::Metrics::Sample::Verification::Fn(
			Root, None, None, None,
		),
	);

	crate::Performance::Metrics::Savings::Cache::Fn(&Report)
}

/// Per-run cache savings over stage records whose `Stage` starts with
/// `Prefix` (for example `Maintain.Gate` or `Maintain.Validate`). Delegates to
/// the single `Performance::Metrics::Savings::Run::Fn` projection.
pub fn Run_Savings(
	Records: &[Hosted::Stage::Record],

	Prefix: &str,
) -> serde_json::Value {
	let Report = crate::Performance::Metrics::Build::Fn(
		&crate::Performance::Metrics::Sample::Input::Struct {
			Stages: Records.to_vec(),

			..Default::default()
		},
	);

	crate::Performance::Metrics::Savings::Run::Fn(&Report, Prefix)
}

/// Project one Select plan and its Impact closure counts into the shared
/// Performance selection metrics; falls back to plain Select counts when the
/// closure cannot be built.
pub fn Selection_With_Impact(
	Root: &std::path::Path,

	Plan: &crate::Validate::Select::Plan,
) -> crate::Performance::Metrics::Selection::Counts::Struct {
	crate::Performance::Metrics::Selection::Counts::Struct::For_Plan(Root, Plan)
}

fn Full_Selection_With_Impact(
	Root: &std::path::Path,
) -> Option<crate::Performance::Metrics::Selection::Counts::Struct> {
	crate::Performance::Metrics::Selection::Counts::Struct::Full_With_Impact(
		Root,
	)
}

/// Combined selection/cache savings object for JSON report extras. Delegates
/// to the single `Performance::Metrics::Savings::JSON::Fn` projection, with the
/// Impact closure counts attached for the selected plan or the full default
/// plan when no selection plan was supplied.
pub fn Savings_JSON(
	Root: &std::path::Path,

	Selection: Option<&crate::Validate::Select::Plan>,

	Records: &[Hosted::Stage::Record],

	Prefix: &str,
) -> serde_json::Value {
	let Selection_Model = match Selection {
		Some(Plan) => Some(Selection_With_Impact(Root, Plan)),

		None => Full_Selection_With_Impact(Root),
	};

	let Report = crate::Performance::Metrics::Build::Fn(
		&crate::Performance::Metrics::Sample::Input::Struct {
			Stages: Records.to_vec(),

			Outcomes: Outcomes(Root),

			Selection: Selection_Model,

			..Default::default()
		},
	);

	crate::Performance::Metrics::Savings::JSON::Fn(
		&Report,
		Selection.map(|Each| Each.Savings_JSON()),
		Prefix,
	)
}

/// One-line selection/cache savings summary for text reports. Delegates to the
/// single `Performance::Metrics::Savings::Summary::Fn` projection, with the
/// Impact closure counts attached for the selected plan or the full default
/// plan.
pub fn Savings_Summary(
	Root: &std::path::Path,

	Selection: Option<&crate::Validate::Select::Plan>,

	Records: &[Hosted::Stage::Record],

	Prefix: &str,
) -> String {
	let Selection_Model = match Selection {
		Some(Plan) => Some(Selection_With_Impact(Root, Plan)),

		None => Full_Selection_With_Impact(Root),
	};

	let Report = crate::Performance::Metrics::Build::Fn(
		&crate::Performance::Metrics::Sample::Input::Struct {
			Stages: Records.to_vec(),

			Outcomes: Outcomes(Root),

			Selection: Selection_Model,

			..Default::default()
		},
	);

	crate::Performance::Metrics::Savings::Summary::Fn(
		&Report,
		Selection.map(|Each| Each.Savings_JSON()),
		Prefix,
	)
}

/// Print the shared verification outcomes in text, JSON or JSONL form.
pub fn Print_Outcomes(
	Root: &std::path::Path,

	JSON: bool,

	JSONL: bool,

	Quiet: bool,
) {
	if JSON {
		let Text = serde_json::to_string_pretty(&Outcomes_JSON(Root))
			.unwrap_or_else(|_| String::from("{}"));

		println!("{Text}");

		return;
	}

	if JSONL {
		print!("{}", Outcomes_JSONL(Root));

		return;
	}

	if Quiet {
		return;
	}

	for Row in Outcomes(Root) {
		println!(
			"OUTCOME stage={} name={} namespace={} cache={} why={} passed={} generator={} input={} configuration={} output={}",
			Row.Stage,
			Row.Name,
			Row.Namespace,
			Row.Cache.As_Str(),
			Row.Why.As_Str(),
			Row.Passed,
			Row.Generator,
			Row.Input_Digest,
			Row.Configuration_Digest,
			Row.Output_Digest,
		);
	}
}

/// Namespaces that hold shared verification pass/report outcome rows.
pub const Verification_Namespaces: &[&str] = &[
	"maintain-validate",
	"maintain-validate-certificate",
	"maintain-gate",
	"maintain-regenerate",
	"maintain-test",
	"maintain-typescript-validity",
	"maintain-provenance-certificate",
	"maintain-provenance-check",
	"maintain-provenance-shard",
	"maintain-documentation-verify",
	"maintain-verification",
];

/// Default bounded verification-ledger entry cap used by prune callers.
pub const Maximum_Entries: usize = 4096;

/// Verification namespaces owned by `Gate::Incremental`'s targeted prune
/// (`maintain-gate` slots plus TypeScript validity); generic callers exclude
/// these so one Gate/Watch/Pipeline cycle never prunes them twice.
pub const Gate_Owned_Namespaces: &[&str] =
	&["maintain-gate", "maintain-typescript-validity"];

/// Verification namespaces owned by `Validate::Prune_Ledger` (validator rows
/// and validator-certificate rows); generic maintenance callers exclude them
/// when `Validate::Run_Gated` already pruned them, so one Gate/Watch/Pipeline
/// cycle never prunes Validate-owned namespaces twice.
pub const Validate_Owned_Namespaces: &[&str] =
	&["maintain-validate", "maintain-validate-certificate"];

/// Verification namespaces excluded from generic maintenance because their
/// owning stage prunes them itself: Gate-owned
/// (`Gate::Incremental::Prune_Owned`) and Validate-owned
/// (`Validate::Prune_Ledger`). Watch, Pipeline and CLI Gate generic prunes pass
/// this list so every namespace is pruned once per cycle.
pub const Generic_Prune_Excluded_Namespaces: &[&str] = &[
	"maintain-gate",
	"maintain-typescript-validity",
	"maintain-validate",
	"maintain-validate-certificate",
];

/// Cross-owner paths whose changes invalidate every verification outcome:
/// registry/ledger metadata, verification model/report/cache/gate contracts,
/// workspace/dependency metadata leaves, and Cargo/.config inputs.
pub const Cross_Owner_Prefixes: &[&str] = &[
	"Element/Maintain/Configuration/Source/Registry.rs",
	"Element/Maintain/Configuration/Source/Registry",
	"Element/Maintain/GeneratorRegistry/Source",
	"Element/Maintain/GeneratorRegistry",
	"Element/Maintain/ValidateModel/Source",
	"Element/Maintain/ValidateModel/Cargo.toml",
	"Element/Maintain/Dependency/Source",
	"Element/Maintain/Dependency/Cargo.toml",
	"Element/Maintain/ServiceGraph/Source",
	"Element/Maintain/ServiceGraph/Cargo.toml",
	"Element/Maintain/KnowledgeCore/Source",
	"Element/Maintain/KnowledgeCore/Cargo.toml",
	"Element/Maintain/PerformanceDocumentation/Source",
	"Element/Maintain/PerformanceDocumentation/Cargo.toml",
	"Element/Maintain/PerformanceCore/Source",
	"Element/Maintain/PerformanceCore/Cargo.toml",
	"Element/Maintain/TemplateCore/Source",
	"Element/Maintain/TemplateCore/Cargo.toml",
	"Element/Maintain/Manual/Source",
	"Element/Maintain/Manual/Cargo.toml",
	"Element/Maintain/Facts/Source",
	"Element/Maintain/Facts/Cargo.toml",
	"Element/Maintain/ToolsCore/Source",
	"Element/Maintain/ToolsCore/Cargo.toml",
	"Element/Maintain/ConfigurationCore/Source",
	"Element/Maintain/ConfigurationCore/Cargo.toml",
	"Element/Maintain/Census/Source",
	"Element/Maintain/Census/Cargo.toml",
	"Element/Maintain/CLIEliminate/Source",
	"Element/Maintain/CLIEliminate/Cargo.toml",
	"Element/Maintain/MaintainDeclaration/Source",
	"Element/Maintain/MaintainDeclaration/Cargo.toml",
	"Element/Maintain/DocumentationCore/Source",
	"Element/Maintain/DocumentationCore/Cargo.toml",
	"Element/Maintain/RunFallback/Source",
	"Element/Maintain/RunFallback/Cargo.toml",
	"Element/Maintain/RunVariable/Source",
	"Element/Maintain/RunVariable/Cargo.toml",
	"Element/Maintain/RunArgument/Source",
	"Element/Maintain/RunArgument/Cargo.toml",
	"Element/Maintain/RunSwitch/Source",
	"Element/Maintain/RunSwitch/Cargo.toml",
	"Element/Maintain/BuildVariable/Source",
	"Element/Maintain/BuildVariable/Cargo.toml",
	"Element/Maintain/BuildFallback/Source",
	"Element/Maintain/BuildFallback/Cargo.toml",
	"Element/Maintain/BuildTarget/Source",
	"Element/Maintain/BuildTarget/Cargo.toml",
	"Element/Maintain/BuildEnvironment/Source",
	"Element/Maintain/BuildEnvironment/Cargo.toml",
	"Element/Maintain/BuildManifest/Source",
	"Element/Maintain/BuildManifest/Cargo.toml",
	"Element/Maintain/BuildError/Source",
	"Element/Maintain/BuildError/Cargo.toml",
	"Element/Maintain/BuildArgument/Source",
	"Element/Maintain/BuildArgument/Cargo.toml",
	"Element/Maintain/RunError/Source",
	"Element/Maintain/RunError/Cargo.toml",
	"Element/Maintain/RunRender/Source",
	"Element/Maintain/RunRender/Cargo.toml",
	"Element/Maintain/RunWorkbench/Source",
	"Element/Maintain/RunWorkbench/Cargo.toml",
	"Element/Maintain/RunMerge/Source",
	"Element/Maintain/RunMerge/Cargo.toml",
	"Element/Maintain/RunProfileModel/Source",
	"Element/Maintain/RunProfileModel/Cargo.toml",
	"Element/Maintain/RunResolve/Source",
	"Element/Maintain/RunResolve/Cargo.toml",
	"Element/Maintain/RunLog/Source",
	"Element/Maintain/RunLog/Cargo.toml",
	"Element/Maintain/RunWatcher/Source",
	"Element/Maintain/RunWatcher/Cargo.toml",
	"Element/Maintain/RunConfig/Source",
	"Element/Maintain/RunConfig/Cargo.toml",
	"Element/Maintain/RunProfile/Source",
	"Element/Maintain/RunProfile/Cargo.toml",
	"Element/Maintain/LanguageAssociations/Source",
	"Element/Maintain/LanguageAssociations/Cargo.toml",
	"Element/Maintain/AssetTables/Source",
	"Element/Maintain/AssetTables/Cargo.toml",
	"Element/Maintain/ContributionGraph/Source",
	"Element/Maintain/ContributionGraph/Cargo.toml",
	"Element/Maintain/VerificationMatrix/Source",
	"Element/Maintain/VerificationMatrix/Cargo.toml",
	"Element/Maintain/FeatureMatrix/Source",
	"Element/Maintain/FeatureMatrix/Cargo.toml",
	"Element/Maintain/CodegenDTO/Source",
	"Element/Maintain/CodegenDTOModel/Source",
	"Element/Maintain/CodegenTier/Source",
	"Element/Maintain/CodegenTransport/Source",
	"Element/Maintain/DeriveDTO/Source",
	"Element/Maintain/DeriveTransport/Source",
	"Element/Maintain/DeriveSkyChannel/Source",
	"Element/Maintain/DeriveHandler/Source",
	"Element/Maintain/FeatureCore/Source",
	"Element/Maintain/FeatureCore/Cargo.toml",
	"Element/Maintain/Generator/Source",
	"Element/Maintain/Generator/Cargo.toml",
	"Element/Maintain/Boundary/Source",
	"Element/Maintain/Boundary/Cargo.toml",
	"Element/Maintain/Manifest/Source",
	"Element/Maintain/Manifest/Cargo.toml",
	"Element/Maintain/Scenario/Source",
	"Element/Maintain/Scenario/Cargo.toml",
	"Element/Maintain/DecisionPolicy/Source",
	"Element/Maintain/DecisionPolicy/Cargo.toml",
	"Element/Maintain/Grammar/Source",
	"Element/Maintain/Grammar/Cargo.toml",
	"Element/Maintain/Configuration/Source/Ownership",
	"Element/Maintain/Configuration/Source/Ownership.rs",
	"Element/Maintain/WorkspaceTopology/Source",
	"Element/Maintain/WorkspaceTopology/Cargo.toml",
	"Element/Maintain/Configuration/Source/Build/Resolution",
	"Element/Maintain/Configuration/Source/Template",
	"Element/Maintain/Configuration/Source/Template.rs",
	"Element/Maintain/Configuration/Source/Configuration",
	"Element/Maintain/Configuration/Source/Configuration.rs",
	"Element/Maintain/Configuration/Source/Validate/Registry.rs",
	"Element/Maintain/Cargo.toml",
	"Cargo.toml",
	"Cargo.lock",
	".config/land",
];

/// Per-namespace counts of one verification-ledger prune pass.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Prune_Namespace_Row {
	/// Verification namespace (`maintain-test`, `maintain-gate`, ...).
	pub Namespace: String,

	/// Semantic stage label owning the namespace.
	pub Stage: String,

	/// Verification rows inspected in this namespace.
	pub Scanned: u64,

	/// Valid verification rows kept in this namespace.
	pub Kept: u64,

	/// Valid stale rows evicted in this namespace.
	pub Pruned: u64,

	/// Corrupt/invalid rows or missing report objects evicted in this
	/// namespace.
	pub Corrupt: u64,

	/// Intended evictions in this namespace still present after collection
	/// (refused by leases/locks or filesystem failures).
	pub Failed: u64,
}

static PENDING_INVALIDATED: std::sync::atomic::AtomicU64 =
	std::sync::atomic::AtomicU64::new(0);

static LAST_PRUNE: std::sync::Mutex<Option<Prune_Report>> =
	std::sync::Mutex::new(None);

/// Counts and reclaimed bytes of one bounded verification-ledger prune pass.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Prune_Report {
	/// Verification rows inspected (corrupt rows and invalid report rows
	/// included).
	pub Scanned: u64,

	/// Valid verification rows kept (`Scanned - Pruned - Corrupt`).
	pub Kept: u64,

	/// Valid stale rows selected for eviction (Keep, extra dead predicate,
	/// cap).
	pub Pruned: u64,

	/// Corrupt/invalid markers or report rows whose report object is
	/// missing/corrupt.
	pub Corrupt: u64,

	/// Intended evictions refused by leases, locks or filesystem failures:
	/// included in `Pruned`/`Corrupt` and still present after collection.
	pub Failed: u64,

	/// Cache bytes reclaimed by the shared collection pass (entry envelopes
	/// and swept objects).
	pub Reclaimed_Bytes: u64,

	/// Cross-owner invalidation entries evicted since the previous prune pass.
	#[serde(default)]
	pub Invalidated: u64,

	/// Per-namespace counts sorted by namespace.
	#[serde(default)]
	pub Namespaces: Vec<Prune_Namespace_Row>,
}

impl Prune_Report {
	/// One-line deterministic summary.
	pub fn Summary(&self) -> String {
		format!(
			"cache-prune scanned={} kept={} pruned={} corrupt={} failed={} reclaimed-bytes={} invalidated={} namespaces={}",
			self.Scanned,
			self.Kept,
			self.Pruned,
			self.Corrupt,
			self.Failed,
			self.Reclaimed_Bytes,
			self.Invalidated,
			self.Namespaces.len()
		)
	}

	/// Serialized prune report.
	pub fn To_JSON(&self) -> serde_json::Value {
		let Namespaces: Vec<serde_json::Value> = self
			.Namespaces
			.iter()
			.map(|Each| {
				serde_json::json!({
					"corrupt": Each.Corrupt,
					"failed": Each.Failed,
					"kept": Each.Kept,
					"namespace": Each.Namespace,
					"pruned": Each.Pruned,
					"scanned": Each.Scanned,
					"stage": Each.Stage,
				})
			})
			.collect();

		serde_json::json!({
			"corrupt": self.Corrupt,
			"failed": self.Failed,
			"invalidated": self.Invalidated,
			"kept": self.Kept,
			"namespaces": Namespaces,
			"pruned": self.Pruned,
			"reclaimed_bytes": self.Reclaimed_Bytes,
			"scanned": self.Scanned,
			"schema": "Land.VerificationCachePrune/1",
		})
	}
}

const Telemetry_Owner: &str =
	"Element/Maintain/Configuration/Source/Validate/Incremental.rs";

/// Whether `Namespace` holds shared verification pass/report outcome rows.
pub fn Is_Verification_Namespace(Namespace: &str) -> bool {
	Verification_Namespaces.iter().any(|Each| *Each == Namespace)
}

/// Cache namespace holding the verification outcome rows of `Stage`.
pub fn Namespace_For_Stage(Stage: &str) -> String {
	match Stage {
		"TypeScriptValidity" | "Maintain.TypeScriptValidity" => {
			String::from("maintain-typescript-validity")
		},

		_ => Namespace_Of(Stage),
	}
}

fn Stage_For_Namespace(Namespace: &str) -> String {
	match Namespace {
		"maintain-test" => String::from("Maintain.Test"),

		"maintain-validate" | "maintain-validate-certificate" => {
			String::from("Maintain.Validate")
		},

		"maintain-gate" => String::from("Maintain.Gate"),

		"maintain-regenerate" => String::from("Maintain.Regenerate"),

		"maintain-typescript-validity" => {
			String::from("Maintain.TypeScriptValidity")
		},

		"maintain-provenance-certificate"
		| "maintain-provenance-check"
		| "maintain-provenance-shard" => String::from("Maintain.Provenance"),

		"maintain-documentation-verify" => {
			String::from("Maintain.Documentation.Verify")
		},

		"maintain-verification" => String::from("Maintain.Verification"),

		Other => Other.to_string(),
	}
}

fn Normalize_Changed(Text: &str) -> String {
	let mut Out = Text.trim().replace('\\', "/");

	while Out.starts_with("./") {
		Out = Out[2..].to_string();
	}

	Out
}

/// Whether any changed path is a cross-owner metadata/config input whose
/// change invalidates every verification outcome cache entry.
pub fn Cross_Owner_Changed(Changed: &[String]) -> bool {
	Changed.iter().any(|Each| {
		let File = Normalize_Changed(Each);

		!File.is_empty()
			&& Cross_Owner_Prefixes.iter().any(|Prefix| {
				File == *Prefix
					|| File.starts_with(&format!("{Prefix}/"))
					|| Prefix.starts_with(&format!("{File}/"))
			})
	})
}

fn Is_Pass_Row(Marker: &Hosted::Stage::Cache::Marker, Name: &str) -> bool {
	let Expected = Pass_Output(&Marker.Stage, Name);

	Marker.Outputs.len() == 1
		&& Marker.Outputs[0].At == Expected.At
		&& Marker.Outputs[0].Digest == Expected.Digest
}

fn Is_Report_Row(Marker: &Hosted::Stage::Cache::Marker, Name: &str) -> bool {
	Marker.Outputs.len() == 1
		&& Marker.Outputs[0].At == Report_At(&Marker.Stage, Name)
		&& !Marker.Outputs[0].Digest.is_empty()
}

/// Scenario cache rows (`Scenario::Cache`) carry two outputs: the canonical
/// pass row plus the scenario report object row under `ScenarioReport.<Name>`.
/// They are verification rows of the shared ledger and must be scanned/pruned
/// like single-output report rows (with the second output as the object
/// digest).
fn Is_Scenario_Slot(Marker: &Hosted::Stage::Cache::Marker, Name: &str) -> bool {
	Marker.Stage == ::Scenario::Cache::Stage && Name.starts_with("scenario:")
}

fn Is_Scenario_Row(Marker: &Hosted::Stage::Cache::Marker, Name: &str) -> bool {
	if !Is_Scenario_Slot(Marker, Name) {
		return false;
	}

	let Expected = Pass_Output(&Marker.Stage, Name);

	Marker.Outputs.len() == 2
		&& Marker.Outputs[0].At == Expected.At
		&& Marker.Outputs[0].Digest == Expected.Digest
		&& Marker.Outputs[1].At == ::Scenario::Cache::Report_At(Name)
		&& !Marker.Outputs[1].Digest.is_empty()
}

fn Report_Digest(
	Marker: &Hosted::Stage::Cache::Marker,
	Name: &str,
) -> Option<String> {
	if Is_Report_Row(Marker, Name) {
		Some(Marker.Outputs[0].Digest.clone())
	} else if Is_Scenario_Row(Marker, Name) {
		Some(Marker.Outputs[1].Digest.clone())
	} else {
		None
	}
}

/// Whether the recorded verification marker reconstructs a valid
/// `Hosted::Stage::Cache::Identity` (valid namespace/name and non-empty
/// generator, input and configuration digests); an invalid identity can never
/// hit and `Outcomes` skips it, so GC treats the row as corrupt.
fn Marker_Identity_Valid(
	Namespace: &str,

	Name: &str,

	Marker: &Hosted::Stage::Cache::Marker,
) -> bool {
	Hosted::Stage::Cache::Identity::New(Namespace, Name, &Marker.Generator)
		.With_Input(&Marker.Input_Digest)
		.With_Configuration(&Marker.Configuration_Digest)
		.Valid()
}

/// Whether a verification report row's content object is missing, hash-corrupt
/// or (for `Scenario::Cache` two-output rows) present with a hash-valid payload
/// that is not a current passing scenario result for this slot
/// (`Scenario::Cache::Decode_Current`: PASS verdict and summary verdict plus a
/// report scenario reference matching `scenario:<ID>`).
fn Report_Corrupt(
	Manager: &Hosted::Cache::Manager::Manager,

	Marker: &Hosted::Stage::Cache::Marker,

	Name: &str,
) -> bool {
	let Some(Digest) = Report_Digest(Marker, Name) else {
		return false;
	};

	let Some(Bytes) = Hosted::Stage::Cache::Read_Object(Manager, &Digest)
	else {
		return true;
	};

	Is_Scenario_Row(Marker, Name)
		&& ::Scenario::Cache::Decode_Current(Name, &Bytes).is_none()
}

fn Probe_Scenario(
	Manager: &Hosted::Cache::Manager::Manager,

	Identity: &Hosted::Stage::Cache::Identity,

	Marker: &Hosted::Stage::Cache::Marker,

	Name: &str,
) -> Hosted::Stage::Cache::Probe {
	let Expected = Pass_Output(&Marker.Stage, Name);

	let Report_At = ::Scenario::Cache::Report_At(Name);

	let Report_Digest = Marker
		.Outputs
		.get(1)
		.map(|Each| Each.Digest.clone())
		.unwrap_or_default();

	let Valid_Object =
		Hosted::Stage::Cache::Read_Object(Manager, &Report_Digest).is_some_and(
			|Bytes| ::Scenario::Cache::Decode_Current(Name, &Bytes).is_some(),
		);

	Hosted::Stage::Cache::Probe(Manager, Identity, |Outputs| {
		if Outputs.len() == 2
			&& Outputs[0].At == Expected.At
			&& Outputs[0].Digest == Expected.Digest
			&& Outputs[1].At == Report_At
			&& Outputs[1].Digest == Report_Digest
			&& Valid_Object
		{
			Hosted::Stage::Cache::Output_State::Current
		} else if Outputs.is_empty() {
			Hosted::Stage::Cache::Output_State::Missing
		} else {
			Hosted::Stage::Cache::Output_State::Changed
		}
	})
}

/// Whether a decoded marker has the shared schema, a non-empty output list and
/// an `Output_Digest` equal to `Digest_Outputs(&Outputs)`. A marker failing
/// this shape is corrupt in prune and targeted invalidation, regardless of its
/// output class; valid-schema markers of other output classes (for example
/// gate section rows) pass this check and stay with their stage owner.
fn Marker_Shape_Valid(Marker: &Hosted::Stage::Cache::Marker) -> bool {
	Marker.Schema == Hosted::Stage::Cache::Schema
		&& !Marker.Outputs.is_empty()
		&& Marker.Output_Digest
			== Hosted::Stage::Cache::Digest_Outputs(&Marker.Outputs)
}

fn Is_Verification_Row(
	Marker: &Hosted::Stage::Cache::Marker,
	Name: &str,
) -> bool {
	Marker_Shape_Valid(Marker)
		&& (Is_Pass_Row(Marker, Name)
			|| Is_Report_Row(Marker, Name)
			|| Is_Scenario_Row(Marker, Name))
}

/// Bounded GC/pruning of the shared verification outcome ledger.
///
/// `Stage` selects one verification namespace (`Namespace_For_Stage`) or every
/// `Verification_Namespaces` entry when empty. Corrupt/invalid markers, report
/// rows whose content-addressed report object is missing or corrupt, rows
/// outside `Keep` (when supplied), rows matched by `Extra` and oldest rows over
/// `Max_Entries` (`0` = no cap; bounded per scanned namespace, ordered by
/// `Updated`, name, producer and source) are evicted in one
/// `Hosted::Stage::Cache::Collect_With_Dead` pass
/// (guarded `Manager::Evict`, leases respected) with the shared object sweep.
/// `Scenario::Cache` two-output pass+report rows are verification rows: their
/// second output (`ScenarioReport.<Name>`) is the report object digest checked
/// for corruption/healing (missing/hash-corrupt object or a payload that is
/// not a current passing scenario result for the slot: malformed or non-pass
/// verdict, failed summary verdict, or report scenario reference not matching
/// `scenario:<ID>`), while the first pass row is validated canonically. A
/// `scenario:` slot in Maintain.Test whose marker has a valid schema/output
/// digest but a non-canonical output shape is also corrupt and evicted by
/// prune/invalidate, as is any verification row whose recorded generator/input/
/// configuration identity fields are incomplete (it can never
/// hit and `Outcomes` skips it).
/// Valid stage markers of other output classes in the same namespace (for
/// example `gate:<Name>#Outcome` sections) are left to their stage owner and
/// never treated as corrupt. Never records a pass outcome, never fails a
/// caller, and emits one `Maintain.Verify.CachePrune` stage record. An active
/// Full/Release bypass scope (`Bypass_Active`) is a no-op: the process-local
/// `Last_Prune` snapshot is cleared (pending invalidation counts stay intact)
/// and an empty `Prune_Report` is returned without scanning or evicting rows.
pub fn Prune(
	Root: &std::path::Path,

	Stage: &str,

	Keep: Option<&[String]>,

	Max_Entries: usize,
) -> Prune_Report {
	Prune_With_Dead(Root, Stage, Keep, Max_Entries, None)
}

/// `Prune` over every verification namespace except `Excluded` (for example
/// `Gate_Owned_Namespaces` when `Gate::Incremental` already pruned its own
/// slots); excluded entries are not scanned, counted or evicted.
pub fn Prune_Except(
	Root: &std::path::Path,

	Excluded: &[&str],

	Keep: Option<&[String]>,

	Max_Entries: usize,
) -> Prune_Report {
	Prune_With_Dead_Except(Root, "", Keep, Max_Entries, None, Excluded)
}

/// `Prune` with an owner-supplied dead-row predicate applied to verification
/// rows after corruption and report-object checks; matched rows are counted as
/// `Pruned` in the same collection pass. `Test::Cache` uses it for removed
/// test-suite paths without duplicating the prune policy or telemetry.
pub fn Prune_With_Dead(
	Root: &std::path::Path,

	Stage: &str,

	Keep: Option<&[String]>,

	Max_Entries: usize,

	Extra: Option<&dyn Fn(&Hosted::Cache::Entry::Entry) -> bool>,
) -> Prune_Report {
	Prune_With_Dead_Except(Root, Stage, Keep, Max_Entries, Extra, &[])
}

/// `Prune_With_Dead` over every verification namespace except `Excluded`.
pub fn Prune_With_Dead_Except(
	Root: &std::path::Path,

	Stage: &str,

	Keep: Option<&[String]>,

	Max_Entries: usize,

	Extra: Option<&dyn Fn(&Hosted::Cache::Entry::Entry) -> bool>,

	Excluded: &[&str],
) -> Prune_Report {
	if Bypass_Active() {
		Clear_Last_Prune();

		return Prune_Report::default();
	}

	let (Report, Measured) = Hosted::Stage::Measure(|| {
		let Manager = Hosted::Stage::Cache::Manager_Of(Root);

		let Before = Manager.Stats();

		let Active: Option<BBTreeSet<String>> =
			Keep.map(|Names| Names.iter().cloned().collect());

		let mut Scanned = 0u64;

		let mut Pruned = 0u64;

		let mut Corrupt = 0u64;

		let mut Scanned_By: BBTreeMap<String, u64> = BBTreeMap::new();

		let mut Pruned_By: BBTreeMap<String, u64> = BBTreeMap::new();

		let mut Corrupt_By: BBTreeMap<String, u64> = BBTreeMap::new();

		let mut Victims: BBTreeSet<(String, String, String, String)> =
			BBTreeSet::new();

		let mut Survivors: Vec<(String, u64, String, String, String)> =
			Vec::new();

		for Entry in Manager.Entries() {
			let In_Target = if Stage.is_empty() {
				Is_Verification_Namespace(&Entry.Namespace)
			} else {
				Entry.Namespace == Namespace_For_Stage(Stage)
			};

			if !In_Target
				|| Excluded.iter().any(|Each| *Each == Entry.Namespace)
			{
				continue;
			}

			let Identity = (
				Entry.Namespace.clone(),
				Entry.Name.clone(),
				Entry.Producer.clone(),
				Entry.Source.clone(),
			);

			let Decoded = serde_json::from_value::<Hosted::Stage::Cache::Marker>(
				Entry.Payload.clone(),
			);

			let Marker = match Decoded {
				Ok(Marker) if Marker_Shape_Valid(&Marker) => Marker,

				_ => {
					Scanned += 1;

					Corrupt += 1;

					*Scanned_By.entry(Entry.Namespace.clone()).or_insert(0) +=
						1;

					*Corrupt_By.entry(Entry.Namespace.clone()).or_insert(0) +=
						1;

					Victims.insert(Identity);

					continue;
				},
			};

			if !Stage.is_empty() && Marker.Stage != Stage {
				continue;
			}

			if !Is_Verification_Row(&Marker, &Entry.Name) {
				if Is_Scenario_Slot(&Marker, &Entry.Name) {
					// A `scenario:<ID>` slot in Maintain.Test must carry the
					// canonical pass or pass+ScenarioReport shape; a marker
					// with a valid schema/output digest but another shape is
					// corrupt and healed by eviction.
					Scanned += 1;

					Corrupt += 1;

					*Scanned_By.entry(Entry.Namespace.clone()).or_insert(0) +=
						1;

					*Corrupt_By.entry(Entry.Namespace.clone()).or_insert(0) +=
						1;

					Victims.insert(Identity);
				}

				// Valid stage markers of other output classes (for example
				// `gate:<Name>#Outcome` sections) stay with their stage owner.
				continue;
			}

			Scanned += 1;

			*Scanned_By.entry(Entry.Namespace.clone()).or_insert(0) += 1;

			let Identity_Current =
				Marker_Identity_Valid(&Entry.Namespace, &Entry.Name, &Marker);

			if !Identity_Current {
				Corrupt += 1;

				*Corrupt_By.entry(Entry.Namespace.clone()).or_insert(0) += 1;

				Victims.insert(Identity);

				continue;
			}

			let Corrupt_Report = Report_Corrupt(&Manager, &Marker, &Entry.Name);

			if Corrupt_Report {
				Corrupt += 1;

				*Corrupt_By.entry(Entry.Namespace.clone()).or_insert(0) += 1;

				Victims.insert(Identity);

				continue;
			}

			if Extra.is_some_and(|Predicate| Predicate(&Entry)) {
				Pruned += 1;

				*Pruned_By.entry(Entry.Namespace.clone()).or_insert(0) += 1;

				Victims.insert(Identity);

				continue;
			}

			if let Some(Active) = &Active {
				if !Active.contains(&Entry.Name) {
					Pruned += 1;

					*Pruned_By.entry(Entry.Namespace.clone()).or_insert(0) += 1;

					Victims.insert(Identity);

					continue;
				}
			}

			Survivors.push((
				Entry.Namespace.clone(),
				Entry.Updated,
				Entry.Name.clone(),
				Entry.Producer.clone(),
				Entry.Source.clone(),
			));
		}

		if Max_Entries > 0 {
			Survivors.sort();

			let mut Index = 0usize;

			while Index < Survivors.len() {
				let Namespace = Survivors[Index].0.clone();

				let mut End = Index;

				while End < Survivors.len() && Survivors[End].0 == Namespace {
					End += 1;
				}

				let Count = End - Index;

				if Count > Max_Entries {
					let Excess = Count - Max_Entries;

					for Each in Survivors[Index..Index + Excess].iter() {
						Pruned += 1;

						*Pruned_By.entry(Namespace.clone()).or_insert(0) += 1;

						Victims.insert((
							Each.0.clone(),
							Each.2.clone(),
							Each.3.clone(),
							Each.4.clone(),
						));
					}
				}

				Index = End;
			}
		}

		let Dead = |Entry: &Hosted::Cache::Entry::Entry| {
			Victims.contains(&(
				Entry.Namespace.clone(),
				Entry.Name.clone(),
				Entry.Producer.clone(),
				Entry.Source.clone(),
			))
		};

		let Collected =
			Hosted::Stage::Cache::Collect_With_Dead(&Manager, None, &Dead);

		let Remaining: BBTreeSet<(String, String, String, String)> = Manager
			.Entries()
			.into_iter()
			.map(|Entry| {
				(Entry.Namespace, Entry.Name, Entry.Producer, Entry.Source)
			})
			.collect();

		let mut Failed_By: BBTreeMap<String, u64> = BBTreeMap::new();

		let mut Failed = 0u64;

		for Victim in &Victims {
			if Remaining.contains(Victim) {
				Failed += 1;

				*Failed_By.entry(Victim.0.clone()).or_insert(0) += 1;
			}
		}

		let Kept = Scanned.saturating_sub(Pruned + Corrupt);

		let Reclaimed_Bytes =
			Before.Bytes.saturating_sub(Collected.Snapshot.Bytes);

		let Invalidated =
			PENDING_INVALIDATED.swap(0, std::sync::atomic::Ordering::Relaxed);

		let mut Namespaces: Vec<Prune_Namespace_Row> = Vec::new();

		for (Namespace, Scanned_Count) in &Scanned_By {
			let Corrupt_Count = Corrupt_By.get(Namespace).copied().unwrap_or(0);

			let Pruned_Count = Pruned_By.get(Namespace).copied().unwrap_or(0);

			Namespaces.push(Prune_Namespace_Row {
				Namespace: Namespace.clone(),

				Stage: Stage_For_Namespace(Namespace),

				Scanned: *Scanned_Count,

				Kept: Scanned_Count
					.saturating_sub(Pruned_Count + Corrupt_Count),

				Pruned: Pruned_Count,

				Corrupt: Corrupt_Count,

				Failed: Failed_By.get(Namespace).copied().unwrap_or(0),
			});
		}

		Prune_Report {
			Scanned,

			Kept,

			Pruned,

			Corrupt,

			Failed,

			Reclaimed_Bytes,

			Invalidated,

			Namespaces,
		}
	});

	if let Ok(mut Guard) = LAST_PRUNE.lock() {
		*Guard = Some(Report.clone());
	}

	let mut Detail = Hosted::Stage::Detail::New(
		Hosted::Stage::Cache_Status::Uncached,
		Hosted::Stage::Why_Rebuilt::Always_Run,
	)
	.With_Success(Report.Failed == 0)
	.With_Changed(Report.Pruned > 0 || Report.Corrupt > 0);

	let Scanned = Report.Scanned.to_string();

	let Kept = Report.Kept.to_string();

	let Pruned = Report.Pruned.to_string();

	let Corrupt = Report.Corrupt.to_string();

	let Failed = Report.Failed.to_string();

	let Output = Hosted::Stage::Digest_Parts(&[
		"land.verification-cache-prune/1",
		Scanned.as_str(),
		Kept.as_str(),
		Pruned.as_str(),
		Corrupt.as_str(),
		Failed.as_str(),
	]);

	Detail = Detail.With_Output(Output.as_str());

	::Generator::Stage::Record(
		"Maintain.Verify.CachePrune",
		Telemetry_Owner,
		Measured,
		Detail,
	);

	Report
}

/// Evict one verification pass/report row slot in the namespace of `Stage`;
/// returns the number of entries removed. Corrupt entries (undecodable,
/// foreign-schema, empty outputs or an `Output_Digest` not matching the
/// recorded rows) and malformed `scenario:<ID>` slots in the slot are healed;
/// valid stage markers of other output classes are left alone. An active
/// Full/Release bypass scope clears the process-local `Last_Prune` snapshot
/// (pending invalidation counts stay intact) and returns 0 without removing
/// rows.
pub fn Invalidate(Root: &std::path::Path, Stage: &str, Name: &str) -> usize {
	if Bypass_Active() {
		Clear_Last_Prune();

		return 0;
	}

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Namespace = Namespace_For_Stage(Stage);

	let Dead = |Entry: &Hosted::Cache::Entry::Entry| {
		if Entry.Namespace != Namespace || Entry.Name != Name {
			return false;
		}

		match serde_json::from_value::<Hosted::Stage::Cache::Marker>(
			Entry.Payload.clone(),
		) {
			Ok(Marker) if Marker.Schema == Hosted::Stage::Cache::Schema => {
				if !Marker_Shape_Valid(&Marker) {
					return true;
				}

				Marker.Stage == Stage
					&& (Is_Verification_Row(&Marker, &Entry.Name)
						|| Is_Scenario_Slot(&Marker, &Entry.Name))
			},

			_ => true,
		}
	};

	let Removed = Hosted::Stage::Cache::Collect_With_Dead(&Manager, None, &Dead)
		.Dead as usize;

	PENDING_INVALIDATED
		.fetch_add(Removed as u64, std::sync::atomic::Ordering::Relaxed);

	Removed
}

/// Evict every entry in the verification namespace of `Stage` (every
/// `Verification_Namespaces` entry when `Stage` is empty), then sweep
/// unreferenced objects; returns the number of entries removed. Used when an
/// owner, generator registry or configuration input changes and every cached
/// outcome of the family must be recomputed. An active Full/Release bypass
/// scope clears the process-local `Last_Prune` snapshot (pending invalidation
/// counts stay intact) and returns 0 without removing rows.
pub fn Invalidate_Stage(Root: &std::path::Path, Stage: &str) -> usize {
	if Bypass_Active() {
		Clear_Last_Prune();

		return 0;
	}

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Target = match Stage.is_empty() {
		true => None,

		false => Some(Namespace_For_Stage(Stage)),
	};

	let Dead = |Entry: &Hosted::Cache::Entry::Entry| {
		match &Target {
			Some(Namespace) => Entry.Namespace == *Namespace,

			None => Is_Verification_Namespace(&Entry.Namespace),
		}
	};

	let Removed = Hosted::Stage::Cache::Collect_With_Dead(&Manager, None, &Dead)
		.Dead as usize;

	PENDING_INVALIDATED
		.fetch_add(Removed as u64, std::sync::atomic::Ordering::Relaxed);

	Removed
}

/// Evict verification pass/report rows for one slot (`Stage`, `Name`) whose
/// recorded semantic generator identity differs from `Generator`, or whose
/// recorded identity fields are incomplete/invalid; corrupt entries in that
/// slot (undecodable, foreign-schema, empty outputs or an `Output_Digest` not
/// matching the recorded rows) are healed regardless of the requested
/// generator, while valid markers of other output classes (for example a gate
/// section marker in the same slot) are left alone. Returns the number of rows
/// removed. Per-slot generator identities include the slot name in most
/// families, so this hook is deliberately scoped to one slot; an empty `Stage`,
/// `Name` or `Generator` is a no-op and never wipes the ledger. For a
/// stage-wide generator or configuration change use `Invalidate_Stage` or prune
/// with the active slot list. An active Full/Release bypass scope clears the
/// process-local `Last_Prune` snapshot (pending invalidation counts stay
/// intact) and returns 0 without removing rows.
pub fn Invalidate_Generator(
	Root: &std::path::Path,

	Stage: &str,

	Name: &str,

	Generator: &str,
) -> usize {
	if Bypass_Active() {
		Clear_Last_Prune();

		return 0;
	}

	if Stage.is_empty() || Name.is_empty() || Generator.is_empty() {
		return 0;
	}

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Namespace = Namespace_For_Stage(Stage);

	let Dead = |Entry: &Hosted::Cache::Entry::Entry| {
		if Entry.Namespace != Namespace || Entry.Name != Name {
			return false;
		}

		let Ok(Marker) = serde_json::from_value::<Hosted::Stage::Cache::Marker>(
			Entry.Payload.clone(),
		) else {
			return true;
		};

		if Marker.Schema != Hosted::Stage::Cache::Schema {
			return true;
		}

		if !Marker_Shape_Valid(&Marker) {
			return true;
		}

		if Marker.Stage != Stage {
			return false;
		}

		(Is_Verification_Row(&Marker, &Entry.Name)
			|| Is_Scenario_Slot(&Marker, &Entry.Name))
			&& (!Marker_Identity_Valid(&Entry.Namespace, &Entry.Name, &Marker)
				|| Marker.Generator != Generator)
	};

	let Removed = Hosted::Stage::Cache::Collect_With_Dead(&Manager, None, &Dead)
		.Dead as usize;

	PENDING_INVALIDATED
		.fetch_add(Removed as u64, std::sync::atomic::Ordering::Relaxed);

	Removed
}

/// Invalidate every verification outcome entry when a cross-owner metadata or
/// configuration path changed; unrelated changes return zero and leave the
/// ledger intact. An active Full/Release bypass scope clears the process-local
/// `Last_Prune` snapshot (pending invalidation counts stay intact) and returns
/// 0 without removing rows.
pub fn Invalidate_Cross_Owner(
	Root: &std::path::Path,

	Changed: &[String],
) -> usize {
	if Bypass_Active() {
		Clear_Last_Prune();

		return 0;
	}

	if !Cross_Owner_Changed(Changed) {
		return 0;
	}

	Invalidate_Stage(Root, "")
}

/// Last completed verification prune report in this process (telemetry
/// snapshot for `Performance::Metrics` and CLI verification reports; no
/// second cache or store).
pub fn Last_Prune() -> Option<Prune_Report> {
	LAST_PRUNE.lock().ok().and_then(|Guard| Guard.clone())
}

/// Pending cross-owner invalidation count not yet folded into a prune report.
pub fn Last_Invalidated() -> u64 {
	PENDING_INVALIDATED.load(std::sync::atomic::Ordering::Relaxed)
}

/// Clear only the process-local last-prune snapshot (leaving pending
/// invalidation counts intact) so a caller can tell whether its own invocation
/// produced a fresh prune report.
pub fn Clear_Last_Prune() {
	if let Ok(mut Guard) = LAST_PRUNE.lock() {
		*Guard = None;
	}
}

/// Reset process-local prune/invalidation snapshots for test isolation.
pub fn Reset_Prune_State() {
	PENDING_INVALIDATED.store(0, std::sync::atomic::Ordering::Relaxed);

	Clear_Last_Prune();
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use ::GeneratorRegistry::Input::Input_Declaration::Struct as Input_Declaration;
use ::GeneratorRegistry::Input::Input_Kind::Enum as Input_Kind;
