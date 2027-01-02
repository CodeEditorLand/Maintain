//! # Regenerate::Run: thin CLI adapter over the shared stage DAG
//!
//! ## Contract
//!
//! - `Fn(DryRun, Full, Release, Outcomes, JSON, JSONL) -> Type<()>`:
//!   - `DryRun == true`: print every stage in
//!     `Stage::RegenerateStageEnum::All()` order with its owner, exact command
//!     and expected green/red states and change nothing.
//!   - Otherwise run `Build::Pipeline::Execution::Run::Fn(&Root, Selection::Regenerate)` - the
//!     one stage DAG/checkpoint orchestrator. `--Full` and `--Release` bypass
//!     every checkpoint cache and never narrow: they call
//!     `Build::Pipeline::Execution::Run_Full::Fn` (no checkpoint probe/record, every stage
//!     body runs) and then run `Documentation::Run::Verify(&Root, &[], true)`
//!     uncached as the release documentation check.
//!   - `--JSON` prints the `Build::Pipeline::Report::Struct` JSON projection with the
//!     shared `Validate::Incremental` `outcomes`, `savings` and additive
//!     `impact` (from `Build::Pipeline::Report::Struct::Impact`, the full default
//!     Impact closure) and `verification_prune` (from
//!     `Build::Pipeline::Report::Struct::Verification_Prune`; null on Full/Release
//!     bypass runs), `shard_provenance` (`Provenance::Shard::Report_JSON`:
//!     per-shard Merkle roots, shard/certificate outcomes and certificate
//!     collector) and `certificate_outcomes`
//!     (`Validate::Certificate::Outcomes_JSON`) keys; `savings` keeps
//!     `cache`/`regenerate`/`selection:null` and adds additive `impact` closure
//!     counts. `--JSONL` prints the report's canonical JSON lines (which
//!     include the Pipeline report's `kind=savings`
//!     `shard_provenance`/`certificate_outcomes` keys and one
//!     `kind=shard-provenance` / `kind=certificate-outcomes` line each when
//!     present), plus the shared outcomes JSONL, one `impact` line and (when a
//!     prune ran) one `verification-prune` line. `--Outcomes` prints the shared
//!     verification outcomes, selection/cache savings summary and (when a prune
//!     ran) a `VERIFICATION-PRUNE` line. Plain text output is unchanged.
//! - `MUST` use the existing owners through the DAG: `Facts::Rest::Run`,
//!   `Build::Order::Check`, `Facts::Ensure::Auto_Gated`,
//!   `Codegen::Engine::All::Fn::Fn`, `Derivation::Catalog`,
//!   `StateAuthority::Derived::Publish::Fn`,
//!   `Store::Derived::Compact::Fn`, `Gate::Fn` and `Manual::Run::Fn`.
//! - Pre-Gate settle: the DAG `StoreCompact` node (grouped under the
//!   `MaintainGate` CLI stage) compacts the Knowledge store at
//!   `Common::Profile::Layout::Build::StoreFile::Const` through
//!   `Store::Derived::Compact::Fn` after the last store-writing stage and
//!   before `Gate::Fn`; an absent store is a no-op and the `compacted`/`no-op`
//!   boolean is logged. Compaction `MUST` stay the last store step before Gate.
//! - `MUST NOT` reimplement a generator, gate or ledger.

/// Print or execute the one ordered regeneration pipeline.
pub fn Fn(
	DryRun: bool,

	Full: bool,

	Release: bool,

	Outcomes: bool,

	JSON: bool,

	JSONL: bool,
) -> ErrorResultType<()> {
	let Root = ::Runtime::Root::Fn::Fn()?;

	if DryRun {
		for Stage in super::Stage::RegenerateStageEnum::All() {
			println!(
				"regenerate: [{}/{}] {}",
				Stage.Order(),
				super::Stage::RegenerateStageEnum::All().len(),
				Stage.Label()
			);

			println!("  owner: {}", Stage.Owner());

			println!("  command: {}", Stage.Command());

			println!("  green: {}", Stage.Green());

			println!("  red: {}", Stage.Red());
		}

		return Ok(());
	}

	let Force = Full || Release;

	let Report = match Force {
		true => {
			crate::Build::Pipeline::Execution::Run_Full::Fn(
				&Root,
				crate::Build::Pipeline::Selection::Enum::Regenerate,
			)
		},

		false => {
			crate::Build::Pipeline::Execution::Run::Fn(
				&Root,
				crate::Build::Pipeline::Selection::Enum::Regenerate,
			)
		},
	}
	.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	if Force {
		crate::Documentation::Run::Verify(&Root, &[], true)?;
	}

	let (Closure, Impact_Error) = match Report.Impact.clone() {
		Some(Closure) => (Some(Closure), None),

		None => {
			match crate::Validate::Impact::Query_Request(
				&Root,
				&crate::Validate::Select::Request::default(),
			) {
				Ok(Query) => (Some(Query.Closure()), None),

				Err(Why) => (None, Some(Why)),
			}
		},
	};

	let Impact = match (&Closure, &Impact_Error) {
		(Some(Closure), _) => Closure.To_JSON(),

		(None, Some(Why)) => serde_json::json!({ "error": Why }),

		(None, None) => {
			serde_json::json!({ "error": "impact closure unavailable" })
		},
	};

	let Savings_Impact = match &Closure {
		Some(Closure) => {
			serde_json::to_value(
				crate::Performance::Metrics::Selection::Impact::Struct::From_Closure(
					Closure,
				),
			)
			.unwrap_or(serde_json::Value::Null)
		},

		None => serde_json::Value::Null,
	};

	let Prune = Report.Verification_Prune.clone();

	if JSON {
		let mut Value = Report.To_JSON();

		if let Some(Object) = Value.as_object_mut() {
			Object.insert(String::from("impact"), Impact.clone());

			Object.insert(
				String::from("verification_prune"),
				Prune
					.as_ref()
					.map(|Each| Each.To_JSON())
					.unwrap_or(serde_json::Value::Null),
			);

			Object.insert(
				String::from("outcomes"),
				crate::Validate::Incremental::Outcomes_JSON(&Root),
			);

			Object.insert(
				String::from("shard_provenance"),
				crate::Provenance::Shard::Report_JSON(&Root),
			);

			Object.insert(
				String::from("certificate_outcomes"),
				crate::Validate::Certificate::Outcomes_JSON(&Root),
			);

			Object.insert(
				String::from("savings"),
				serde_json::json!({
					"cache": crate::Validate::Incremental::Cache_Savings(&Root),
					"impact": Savings_Impact,
					"regenerate": Report.Cache_Savings(),
					"selection": serde_json::Value::Null,
				}),
			);
		}

		let Text = serde_json::to_string_pretty(&Value)
			.unwrap_or_else(|_| String::from("{}"));

		println!("{Text}");
	} else if JSONL {
		print!("{}", Report.To_JSONL());

		print!("{}", crate::Validate::Incremental::Outcomes_JSONL(&Root));

		if let Ok(Line) = serde_json::to_string(
			&serde_json::json!({"impact":Impact,"kind":"impact"}),
		) {
			println!("{Line}");
		}

		if let Some(Prune) = &Prune {
			println!(
				"{}",
				serde_json::json!({"kind":"verification-prune","verification_prune":Prune.To_JSON()})
			);
		}
	} else if Outcomes {
		crate::Validate::Incremental::Print_Outcomes(
			&Root, false, false, false,
		);

		println!(
			"SAVINGS {}",
			crate::Validate::Incremental::Savings_Summary(
				&Root,
				None,
				&Hosted::Stage::Read(),
				"Maintain.Regenerate",
			)
		);

		if let Some(Prune) = &Prune {
			println!("VERIFICATION-PRUNE {}", Prune.Summary());
		}
	}

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
