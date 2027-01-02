//! # Registry::Codegen::Coverage: one-row generator/verb/artifact/gate/ledger coverage projection
//!
//! ## Contract
//!
//! - `Issues(Generators, Verbs, Derivations, Gate_Registered, Ledger_ID_Of)` is
//!   the pure coverage check over the committed rows: it fails when a generator
//!   row has no verb, artifact (Outputs), gate or ledger projection mapping, when
//!   a codegen operation verb has no matching `Maintain.Codegen.<Name>` generator
//!   row (or more than one), when a generator names an unknown codegen verb, when
//!   a generator gate does not resolve, when a generator-section derivation has no
//!   generator row, or when a derivation declares no CLI verb.
//! - `Fn()` runs `Issues` over the live `GeneratorRegistry` tables with the
//!   typed gate lookup and `Generator_Ledger` projection, and additionally checks
//!   that every derivation verb is projected into `GeneratorRegistry::CLI::CLI_Verbs`
//!   and every projected CLI verb names a derivation verb or the two built-in
//!   verbs. No new gate or ratchet is added: this is a plain test/coverage helper.
//!
//! ## Limits
//!
//! - Read-only coverage only; it never runs a generator, gate or validator and
//!   never invents rows. Ledger rows are the `Generator_Ledger` projections of
//!   the generator rows; codegen verb rows remain the authored verb table, checked
//!   for agreement with generator rows.

/// Coverage findings over one set of committed generator/verb/derivation rows.
pub fn Issues(
	Generators: &[::GeneratorRegistry::Generator::Struct],
	Verbs: &[super::Verb::Struct],
	Derivations: &[::GeneratorRegistry::Derivation::Struct],
	Gate_Registered: &dyn Fn(&str) -> bool,
	Ledger_ID_Of: &dyn Fn(&str) -> &'static str,
) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	let mut Seen: Vec<&str> = Vec::new();

	for Row in Generators {
		if Row.ID.trim().is_empty() {
			Out.push(String::from("generator row with empty ID"));

			continue;
		}

		if Seen.contains(&Row.ID) {
			Out.push(format!(
				"generator `{}` is registered more than once",
				Row.ID
			));
		}

		Seen.push(Row.ID);

		if let Err(Why) = ::GeneratorRegistry::Generator::Validate::Fn(Row) {
			Out.push(Why);
		}

		let Verb_Mapped = !Row.Verb.is_empty();

		let Artifact_Mapped = !Row.Outputs.is_empty();

		let Gate_Mapped = !Row.Gate.is_empty() && Gate_Registered(Row.Gate);

		let Projected = Ledger_ID_Of(Row.ID);

		let Ledger_Mapped = !Projected.is_empty() && Projected == Row.ID;

		if Verb_Mapped
			&& !Verbs.iter().any(|Each| Each.Name == Row.Verb)
		{
			Out.push(format!(
				"generator `{}` names verb `{}` which is not a codegen verb row",
				Row.ID, Row.Verb
			));
		}

		if !Row.Gate.is_empty() && !Gate_Registered(Row.Gate) {
			Out.push(format!(
				"generator `{}` gate `{}` is not a registered gate or check",
				Row.ID, Row.Gate
			));
		}

		if Row.ID.starts_with("Maintain.Codegen.") && Row.Verb.is_empty() {
			Out.push(format!(
				"codegen generator `{}` has no verb mapping",
				Row.ID
			));
		}

		if !(Verb_Mapped || Artifact_Mapped || Gate_Mapped || Ledger_Mapped) {
			Out.push(format!(
				"generator `{}` has no verb, artifact, gate or ledger mapping",
				Row.ID
			));
		}

		if !Ledger_Mapped {
			Out.push(format!(
				"generator `{}` has no ledger mapping (projected ledger id `{Projected}`)",
				Row.ID
			));
		}
	}

	for Row in Verbs {
		if Row.Name.is_empty() {
			Out.push(String::from("codegen verb row with empty Name"));

			continue;
		}

		if Row.Operation_Order.is_none() {
			if Row.Non_Operation.is_empty() {
				Out.push(format!(
					"codegen verb `{}` is neither an operation nor a classified non-operation",
					Row.Name
				));
			}

			if !super::Ledger_ID::Fn(Row).is_empty() {
				Out.push(format!(
					"non-operation codegen verb `{}` claims a generator ledger id",
					Row.Name
				));
			}

			continue;
		}

		let ID = format!("Maintain.Codegen.{}", Row.Name);

		let Matches = Generators
			.iter()
			.filter(|Each| Each.ID == ID.as_str() && Each.Verb == Row.Name)
			.count();

		if Matches != 1 {
			Out.push(format!(
				"codegen verb `{}` has {Matches} matching generator row(s) `{ID}` (expected 1)",
				Row.Name
			));
		}
	}

	for Row in Derivations {
		if Row.ID.trim().is_empty() {
			Out.push(String::from("derivation row with empty ID"));

			continue;
		}

		if Row.Verb.is_empty() {
			Out.push(format!(
				"derivation `{}` has no CLI verb mapping",
				Row.ID
			));
		}

		if Row.Section == ::GeneratorRegistry::Ledger::Section::Enum::Generators
			&& !Generators.iter().any(|Each| Each.ID == Row.ID)
		{
			Out.push(format!(
				"generator-section derivation `{}` has no generator row",
				Row.ID
			));
		}
	}

	Out
}

/// Coverage findings over the live registry tables plus the CLI verb projection.
pub fn Fn() -> Vec<String> {
	let Cli = ::GeneratorRegistry::CLI::CLI_Verbs::Fn();

	let Derivations = ::GeneratorRegistry::Derivation::Derivations::Fn();

	let mut Out = Issues(
		::GeneratorRegistry::Generator::Generators::Fn(),
		super::Verbs::Fn(),
		Derivations,
		&Gate_Registered,
		&Generator_Ledger_ID,
	);

	for Row in Derivations {
		if !Row.Verb.is_empty()
			&& !Cli.iter().any(|Each| Each.Name == Row.Verb)
		{
			Out.push(format!(
				"derivation `{}` verb `{}` has no CLI verb projection",
				Row.ID, Row.Verb
			));
		}
	}

	for Row in &Cli {
		let Known = Row.Name == "Codegen"
			|| Row.Name == "Derivations"
			|| Derivations
				.iter()
				.any(|Each| Each.Verb == Row.Name)
			|| ::GeneratorRegistry::Generator::Generators::Fn()
				.iter()
				.any(|Each| {
					::GeneratorRegistry::CLI::CLI_Verbs::Regen_Verb(Each.Regen)
						== Some(Row.Name)
				});

		if !Known {
			Out.push(format!(
				"CLI verb `{}` has no derivation or generator row",
				Row.Name
			));
		}
	}

	for Row in ::GeneratorRegistry::Generator::Generators::Fn() {
		if let Some(Verb) = ::GeneratorRegistry::CLI::CLI_Verbs::Regen_Verb(Row.Regen) {
			if !Cli.iter().any(|Each| Each.Name == Verb) {
				Out.push(format!(
					"generator `{}` regen verb `{Verb}` has no CLI verb projection",
					Row.ID
				));
			}
		}
	}

	Out
}

fn Gate_Registered(Name: &str) -> bool {
	crate::Gate::Checks::Find(Name).is_some()
		|| crate::Registry::Derivation::Gates::Fn()
			.iter()
			.any(|Each| Each.Name == Name)
}

fn Generator_Ledger_ID(ID: &str) -> &'static str {
	::GeneratorRegistry::Derivation::Generator_Ledger::Fn(ID).ID
}
