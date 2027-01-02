//! # Gate::Check::Surface::Internal::Knowledge_DCE_Services_Check: Rest's Disable policy and the derived service graph agree
//!
//! ## Contract
//!
//! - `Fn`: run the typed static service graph (`ServiceGraph::Validate::Fn`,
//!   `Witness:false`) once and compare it with Rest's one witness
//!   (`Rest::Disable::Witness::Fn`):
//!   - every witness module must exist in the vendored editor source (no stale
//!     witness path - the historic `update/electron-browser` entry was removed
//!     for exactly this reason);
//!   - every `DisabledImpact` row's registrant that is a witness selection must
//!     be withheld by `Rest::Disable::Retained::Fn` (a module whose services
//!     still have consumers outside the disabled set must not be blanked);
//!   - every zero-dependent prune candidate (`Analysis.Unused`) must name a
//!     real vendored module and must not be registered by a witness-disabled
//!     module.
//! - `MUST` reuse `ServiceGraph::{Validate, DisabledImpact,
//!   DisableWitnessModules}` and `Rest::Disable::{Witness, Retained}`; no
//!   module list is repeated here.
//! - `MUST NOT` write: reads the generated facts and authored sources only.
//!
//! ## Limits
//!
//! - The witness is a differential selection, not an allowlist: this gate
//!   checks its consistency with the derived graph, it does not promote prune
//!   candidates into removals (per-entry module reachability is deferred).
//! - One leaf of `Gate::Check::Surface`; the parent module owns the shared
//!   contract.

/// Whether Rest's disable witness, retained set and the derived service graph
/// agree.
///
/// # Errors
///
/// Returns one joined message listing every disagreement, or the service
/// graph's own refusal when the facts cannot be analysed.
pub fn Fn() -> Result<(), String> {
	let LandRoot =
		::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	let Options = ::ServiceGraph::Options::ServiceGraphOptionsRow {
		Witness: false,
		..Default::default()
	};

	let Validation = ::ServiceGraph::Validate::Fn(&LandRoot, &Options)?;

	let Witness = Rest::Disable::Witness::Fn();

	let Projected = ::ServiceGraph::DisableWitnessModules::Fn();

	let EditorSource = LandRoot
		.join("Dependency")
		.join("Microsoft")
		.join("Dependency")
		.join("Editor")
		.join("src");

	let mut Findings: Vec<String> = Vec::new();

	if Witness.len() != Projected.len() {
		Findings.push(format!(
			"ServiceGraph::DisableWitnessModules projected {} module(s) from \
			 {} Rest::Disable::Witness selection(s); the projection must be \
			 one-to-one",
			Projected.len(),
			Witness.len()
		));
	}

	// 1. No stale witness module: every projected `vs/...ts` path is real.
	for Module in &Projected {
		if !EditorSource.join(Module).exists() {
			Findings.push(format!(
				"Rest::Disable::Witness names `{Module}` but the vendored \
				 editor source has no such module; remove the stale selection \
				 or restore the module"
			));
		}
	}

	// 2. Every impact registrant that is a witness selection is withheld.
	let Impact =
		::ServiceGraph::DisabledImpact::Fn(&Validation.Graph, &Projected);

	for Row in &Impact {
		for Registrant in &Row.registrants {
			let Some(Index) =
				Projected.iter().position(|Each| Each == Registrant)
			else {
				continue;
			};

			let Some(Selection) = Witness.get(Index) else {
				continue;
			};

			if !Rest::Disable::Retained::Fn(Selection) {
				Findings.push(format!(
					"disabling witness module `{Registrant}` would leave \
					 service `{}` without a registrant while {} outside \
					 consumer(s) remain (e.g. {}); Rest::Disable::Retained must \
					 withhold it or the module must leave the witness",
					Row.service,
					Row.consumersOutside.len(),
					Row.consumersOutside
						.first()
						.map(String::as_str)
						.unwrap_or("")
				));
			}
		}
	}

	// 3. Zero-dependent prune candidates name real modules and are not already
	//    disabled by the witness.
	let WitnessSet: BBTreeSet<&str> =
		Projected.iter().map(String::as_str).collect();

	for Candidate in &Validation.Analysis.Unused {
		let Module = ::ServiceGraph::NormalizePath::Fn(&Candidate.module);

		let Normalized = match Module.ends_with(".js") {
			true => {
				let mut Each = Module.clone();

				Each.truncate(Each.len() - 3);

				Each.push_str(".ts");

				Each
			},

			false => Module.clone(),
		};

		if WitnessSet.contains(Normalized.as_str()) {
			Findings.push(format!(
				"prune candidate `{}` ({}) lives in witness-disabled module \
				 `{Normalized}`; the plan's Unused list and DisabledImpact \
				 disagree",
				Candidate.id, Candidate.symbol
			));
		}

		if !EditorSource.join(&Normalized).exists()
			&& !EditorSource.join(&Module).exists()
		{
			Findings.push(format!(
				"prune candidate `{}` names `{}`, which is not a vendored \
				 editor module",
				Candidate.id, Candidate.module
			));
		}
	}

	if Findings.is_empty() {
		Ok(())
	} else {
		Err(format!(
			"{} Disable-witness/service-graph disagreement(s): {}",
			Findings.len(),
			Findings.join("; ")
		))
	}
}

use bbtree::unsync::BBTreeSet;
