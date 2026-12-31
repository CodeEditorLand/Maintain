//! # Gate::Generation::At::Generation_Registry_Check_At: The generation registry check at an explicit root.
//!
//! ## Contract
//!
//! - `Fn`: The generation registry check at an explicit root.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::At`; the parent module owns the shared
//!   contract.

/// The generation registry check at an explicit root.
pub fn Fn(LandRoot:&Path) -> Result<(), String> {
	Check(LandRoot, &crate::Registry::Ledger::Fn())
}

/// The generation registry check over an explicit ledger view.
pub fn Check(
	LandRoot:&Path,

	Ledger:&crate::Registry::Ledger::RegistryLedgerRow,
) -> Result<(), String> {
	if Ledger.Schema != "Land.Generation/1" {
		return Err(format!(
			"generation ledger schema `{}` is not `Land.Generation/1`",
			Ledger.Schema
		));
	}

	let mut Owners:BBTreeMap<&str, &crate::Registry::Ledger::Owner::LedgerOwnerRow> =
		BBTreeMap::new();

	for Owner in &Ledger.Owners {
		if Owner.Name.is_empty() {
			return Err(String::from("generation owner has an empty Name"));
		}

		if Owners.insert(Owner.Name.as_str(), Owner).is_some() {
			return Err(format!(
				"generation owner `{}` is declared twice",
				Owner.Name
			));
		}

		if Owner.Provides.is_empty() {
			return Err(format!(
				"generation owner `{}` provides nothing",
				Owner.Name
			));
		}

		let Expected = format!("Element/{}", Owner.Name);

		if Owner.Root != Expected {
			return Err(format!(
				"generation owner `{}` root `{}` does not match `{Expected}`",
				Owner.Name, Owner.Root
			));
		}

		if !LandRoot.join(&Owner.Root).is_dir() {
			return Err(format!(
				"generation owner `{}` root `{}` is missing",
				Owner.Name, Owner.Root
			));
		}

		if !LandRoot
			.join(&Owner.Root)
			.join(Common::Surface::Path::Roots::SourceRoot::Const)
			.is_dir()
		{
			return Err(format!(
				"generation owner `{}` root `{}` has no `{}` source tree",
				Owner.Name,
				Owner.Root,
				Common::Surface::Path::Roots::SourceRoot::Const
			));
		}
	}

	let mut IDs:BBTreeSet<&str> = BBTreeSet::new();

	for Row in &Ledger.Generators {
		for (Field, Value) in [
			("ID", &Row.ID),
			("Owner", &Row.Owner),
			("Producer", &Row.Producer),
			("Source", &Row.Source),
			("Status", &Row.Status),
			("Model", &Row.Model),
			("Renderer", &Row.Renderer),
			("Effect", &Row.Effect),
			("Gate", &Row.Gate),
		] {
			if Value.is_empty() {
				return Err(format!(
					"generation row `{}` has an empty {Field}",
					Row.ID
				));
			}
		}

		if !IDs.insert(Row.ID.as_str()) {
			return Err(format!(
				"generation row `{}` is declared twice",
				Row.ID
			));
		}

		if !matches!(
			Row.Status.as_str(),
			"Registered" | "Migrated" | "Legacy" | "Retired"
		) {
			return Err(format!(
				"generation row `{}` has unknown Status `{}`",
				Row.ID, Row.Status
			));
		}

		if !matches!(
			Row.Renderer.as_str(),
			"tsrs" | "Template" | "Quote" | "Serde" | "JSON" | "Raw"
		) {
			return Err(format!(
				"generation row `{}` has unknown Renderer `{}`",
				Row.ID, Row.Renderer
			));
		}

		let Some(Owner) = Owners.get(Row.Owner.as_str()) else {
			return Err(format!(
				"generation row `{}` names unknown owner `{}`",
				Row.ID, Row.Owner
			));
		};

		if Row.Inputs.is_empty() {
			return Err(format!("generation row `{}` has no Inputs", Row.ID));
		}

		if !LandRoot.join(&Row.Source).is_file() {
			return Err(format!(
				"generation row `{}` source `{}` is missing",
				Row.ID, Row.Source
			));
		}

		if !Row.Source.starts_with(&format!("{}/", Owner.Root)) {
			return Err(format!(
				"generation row `{}` source `{}` is outside owner root `{}`",
				Row.ID, Row.Source, Owner.Root
			));
		}

		for Output in &Row.Outputs {
			if !crate::Gate::Generation::Check::Generation_Path_Spelling_Ok::Fn(
				Output.split('#').next().unwrap_or(Output.as_str()),
			) {
				return Err(format!(
					"generation row `{}` output `{Output}` does not use the \
					 Surface::Path roots",
					Row.ID
				));
			}
		}
	}

	let Discovered =
		crate::Gate::Generation::Discover::Generation_Discover::Fn(LandRoot)?;

	let mut Discovered_IDs:BBTreeSet<String> = BBTreeSet::new();

	for Each in &Discovered {
		if !Discovered_IDs.insert(Each.ID.clone()) {
			return Err(format!("generator `{}` is discovered twice", Each.ID));
		}

		let Rows:Vec<&crate::Registry::Ledger::Row::LedgerRowRow> =
			Ledger.Generators.iter().filter(|Row| Row.ID == Each.ID).collect();

		if Rows.len() != 1 {
			return Err(format!(
				"discovered generator `{}` has {} registry rows, expected 1",
				Each.ID,
				Rows.len()
			));
		}

		let Row = Rows[0];

		if Row.Status == "Retired" {
			return Err(format!(
				"discovered generator `{}` is marked Retired",
				Each.ID
			));
		}

		if Row.Source != Each.Source {
			return Err(format!(
				"generator `{}` source `{}` differs from discovery `{}`",
				Each.ID, Row.Source, Each.Source
			));
		}

		if Row.Producer != Each.Producer {
			return Err(format!(
				"generator `{}` producer `{}` differs from discovery `{}`",
				Each.ID, Row.Producer, Each.Producer
			));
		}
	}

	for Row in &Ledger.Generators {
		if Discovered_IDs.contains(&Row.ID) || Row.Status == "Retired" {
			continue;
		}

		// A planned row is Registered and gated `Planned`; every other row
		// must be discovered.
		if Row.Status == "Registered" && Row.Gate == "Planned" {
			continue;
		}

		return Err(format!(
			"generation row `{}` is stale: no discovered generator",
			Row.ID
		));
	}

	// Provenance columns are required on every live generator row and must
	// agree with the declared outputs and certificate.
	for Row in &Ledger.Generators {
		if Row.Status == "Retired" {
			continue;
		}

		for (Field, Value) in [
			("Version", &Row.Version),
			("Schema", &Row.Schema),
			("Regen", &Row.Regen),
			("Policy", &Row.Policy),
		] {
			if Value.is_empty() {
				return Err(format!(
					"generation row `{}` has an empty {Field}",
					Row.ID
				));
			}
		}

		if !::Generator::Provenance::Contract::Policy_Allowed(&Row.Policy) {
			return Err(format!(
				"generation row `{}` has unknown Policy `{}`",
				Row.ID, Row.Policy
			));
		}

		let Expected =
			::Generator::Provenance::Contract::Expected_Policy(&Row.Outputs);

		if Row.Policy != Expected {
			return Err(format!(
				"generation row `{}` Policy `{}` does not match its outputs \
				 (expected `{Expected}`)",
				Row.ID, Row.Policy
			));
		}

		if !Row.Certificate.is_empty()
			&& !LandRoot.join(&Row.Certificate).is_file()
		{
			return Err(format!(
				"generation row `{}` certificate `{}` is missing",
				Row.ID, Row.Certificate
			));
		}
	}

	// Declared artifact families that are not discovered from a generator scan
	// carry the same provenance columns and must not reuse a generator id.
	for Row in &Ledger.Artifacts {
		for (Field, Value) in [
			("ID", &Row.ID),
			("Domain", &Row.Domain),
			("Producer", &Row.Producer),
			("Source", &Row.Source),
			("Version", &Row.Version),
			("Schema", &Row.Schema),
			("Regen", &Row.Regen),
			("Policy", &Row.Policy),
		] {
			if Value.is_empty() {
				return Err(format!(
					"artifact row `{}` has an empty {Field}",
					Row.ID
				));
			}
		}

		if !IDs.insert(Row.ID.as_str()) {
			return Err(format!(
				"artifact row `{}` id is already declared",
				Row.ID
			));
		}

		if !LandRoot.join(&Row.Source).is_file() {
			return Err(format!(
				"artifact row `{}` source `{}` is missing",
				Row.ID, Row.Source
			));
		}

		if !::Generator::Provenance::Contract::Policy_Allowed(&Row.Policy) {
			return Err(format!(
				"artifact row `{}` has unknown Policy `{}`",
				Row.ID, Row.Policy
			));
		}

		let Expected =
			::Generator::Provenance::Contract::Expected_Policy(&Row.Outputs);

		if Row.Policy != Expected {
			return Err(format!(
				"artifact row `{}` Policy `{}` does not match its outputs \
				 (expected `{Expected}`)",
				Row.ID, Row.Policy
			));
		}

		if !Row.Certificate.is_empty()
			&& !LandRoot.join(&Row.Certificate).is_file()
		{
			return Err(format!(
				"artifact row `{}` certificate `{}` is missing",
				Row.ID, Row.Certificate
			));
		}

		for Output in &Row.Outputs {
			if !crate::Gate::Generation::Check::Generation_Path_Spelling_Ok::Fn(
				Output.split('#').next().unwrap_or(Output.as_str()),
			) {
				return Err(format!(
					"artifact row `{}` output `{Output}` does not use the \
					 Surface::Path roots",
					Row.ID
				));
			}
		}
	}

	Ok(())
}

use std::path::Path;

use bbtree::unsync::{
	BBTreeMap,
	BBTreeSet,
};
