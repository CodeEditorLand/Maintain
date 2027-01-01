//! # CLI::Run::Inspect::Report::ServiceGraph: print or validate the static service graph
//!
//! ## Contract
//!
//! - `Fn(JSON, Out, Disabled, Sides, NoWitness, Root) -> Type<()>`: the
//!   `ServiceGraph` verb. Runs `ServiceGraph::Validate::Fn`, prints the text
//!   report (or JSON with `--JSON`), optionally writes the JSON report to
//!   `--Out`, and refuses when any error finding is present.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the analysis lives in `ServiceGraph`.

/// Print or validate the static service graph.
pub fn Fn(
	JSON:bool,

	Out:Option<std::path::PathBuf>,

	Disabled:Vec<String>,

	Sides:Vec<String>,

	NoWitness:bool,

	Root:Option<std::path::PathBuf>,
) -> ErrorResultType<()> {

	let LandRoot = match Root {
		Some(Root) => {
			dunce::canonicalize(&Root)
				.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::IO)?
		},

		None => Root::Fn::Fn()?,
	};

	// `ServiceGraph` is a read-only report/check: verify facts and refuse stale
	// ones with the regeneration instruction; never write or run Rest here.
	::Facts::Ensure::Check(&LandRoot)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	let Options = ::ServiceGraph::Options::ServiceGraphOptionsRow {
		Witness:!NoWitness,

		..::ServiceGraph::Options::ServiceGraphOptionsRow::default()
	};

	let Result = ::ServiceGraph::Validate::Fn(&LandRoot, &Options)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	let Errors:Vec<&::ServiceGraph::Model::Finding> = Result
		.Findings
		.iter()
		.filter(|Finding| Finding.severity == "error")
		.collect();

	let Warnings:Vec<&::ServiceGraph::Model::Finding> = Result
		.Findings
		.iter()
		.filter(|Finding| Finding.severity == "warning")
		.collect();

	let Report =
		::ServiceGraph::Report::JSON::Fn(&Result, &Disabled, &Sides);

	let Rendered = serde_json::to_string_pretty(&Report).map_err(|Why| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(format!("report: {Why}"))
	})?;

	if let Some(Out) = &Out {
		Hosted::File::WriteChanged::Fn(Out, &format!("{Rendered}\n")).map_err(
			|Cause| {
				::Generator::Runtime::Error::RuntimeErrorEnum::IO(std::io::Error::other(
					Cause,
				))
			},
		)?;

		let _ = Hosted::Scan::Cache::Invalidate_Any(Out);
	}

	if JSON {
		println!("{Rendered}");
	} else {
		let Summary = &Result.Summary;

		println!(
			"Service graph: {} ({} errors, {} warnings)",

			match Errors.is_empty() {
				true => "PASS",

				false => "FAIL",
			},

			Errors.len(),

			Warnings.len()
		);

		println!(
			"  facts: {} services ({} unique ids), {} consumer edges",

			Summary.facts.services,

			Summary.facts.uniqueServiceIDs,

			Summary.facts.consumers
		);

		println!(
			"  workbench: {} registrations ({} registerSingleton, {} collection.set) cover {} service ids; {} unresolved, {} dynamic",

			Summary.workbench.registrations,

			Summary.workbench.registerSingleton,

			Summary.workbench.collectionSet,

			Summary.workbench.distinctRegistered,

			Summary.workbench.unresolved,

			Summary.workbench.dynamic
		);

		println!(
			"  exposed: {} Resolve() services, {} without registrant",

			Summary.workbench.exposedResolved,

			Summary.workbench.exposedUnregistered
		);

		println!(
			"  bag: {} declared / {} populated / {} read keys; {} undeclared reads, {} unpopulated reads, {} declared-not-populated",

			Summary.bag.declared,

			Summary.bag.populated,

			Summary.bag.read,

			Summary.bag.undeclaredReads,

			Summary.bag.unpopulatedReads,

			Summary.bag.declaredNotPopulated
		);

		println!(
			"  tauri: {} .manage() providers, {} managed types derived from Rust, {} State<T> consumer types across {} files; {} unmanaged, {} untyped providers",

			Summary.tauri.manageCalls,

			Summary.tauri.derivedManagedTypes,

			Summary.tauri.stateConsumerTypes,

			Summary.tauri.stateConsumerFiles,

			Summary.tauri.missingProviders,

			Summary.tauri.unresolvedProviders
		);

		if !Errors.is_empty() {
			println!("\nErrors:");

			for Finding in &Errors {
				println!("  [{}] {}", Finding.id, Finding.message);
			}
		}

		if !Warnings.is_empty() {
			println!("\nWarnings:");

			for Finding in &Warnings {
				println!("  [{}] {}", Finding.id, Finding.message);
			}
		}

		let DisabledImpact = match Disabled.is_empty() {
			true => Vec::new(),

			false => {
				::ServiceGraph::DisabledImpact::Fn(
					&Result.Graph,

					&Disabled,
				)
			},
		};

		if !DisabledImpact.is_empty() {
			println!("\nDisabled-module impact:");

			for Entry in &DisabledImpact {
				let Preview = Entry
					.consumersOutside
					.iter()
					.take(6)
					.cloned()
					.collect::<Vec<_>>()
					.join(", ");

				let Suffix = match Entry.consumersOutside.len() > 6 {
					true => ", ...",

					false => "",
				};

				println!(
					"  {}: registered only by {}; {} outside consumers remain ({Preview}{Suffix})",

					Entry.service,

					Entry.registrants.join(", "),

					Entry.consumersOutside.len()
				);
			}
		}

		if !Sides.is_empty() {
			let Profile = ::ServiceGraph::Profile::ServiceGraphProfile {
				ReachableSides:Sides.clone(),

				DisabledModules:Disabled.clone(),

				IncludeUnknown:false,
			};

			let Reachability =
				::ServiceGraph::ProfileReachability::Fn(&Result, &Profile);

			println!(
				"\nProfile sides=[{}]: {} prune candidates (zero-dependent services reachable on these sides)",

				Reachability.reachableSides.join(", "),

				Reachability.pruneCandidates.len()
			);
		}

		if let Some(Out) = &Out {
			println!("\nJSON report: {}", Out.display());
		}
	}

	match Errors.is_empty() {
		true => Ok(()),

		false => {
			Err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused(format!(
				"service graph: {} error(s), {} warning(s)",

				Errors.len(),

				Warnings.len()
			)))
		},
	}
}

use ::Generator::Runtime::Error::Result::ErrorResultType;

use ::Runtime::Root;
