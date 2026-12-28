//! # CLI::Run::Generate::KnowledgeDCE: generate, check or query the DCE plan.
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Check>, <JSON>, <Profile>, <Variant>, <NoServices>, <Out>) ->
//!   Type<()>`: the `KnowledgeDCE` verb:
//!   - default: regenerate the artifacts if changed;
//!   - `--Check`: verify freshness without writing anything;
//!   - `--JSON`: print the machine-readable report;
//!   - `--Profile <name>` / `--Variant <profile>+<Overlay>`: print one
//!     decision;
//!   - `--NoServices`: skip the static DI service graph stage;
//!   - `--Out <file>`: also write the plan JSON to `<file>`.
//! - Exits with status 1 when an invariant fails, an artifact is stale under
//!   `--Check`, or a queried profile/variant is unknown; 0 otherwise.
//!
//! ## Limits
//!
//! - Writes only `.config/land/generated/knowledge-dce/*`, the generated
//!   `RouteDispatch.ts` helper and the optional `--Out` file.

/// Generate, check or query the knowledge-driven DCE plan.
pub fn Fn(
	Root:Option<std::path::PathBuf>,

	Check:bool,

	JSON:bool,

	Profile:Option<String>,

	Variant:Option<String>,

	NoServices:bool,

	Out:Option<std::path::PathBuf>,
) -> Type<()> {
	let Root = match Root {
		Some(Each) => {
			if Each.is_absolute() {
				Each
			} else {
				std::env::current_dir()?.join(Each)
			}
		},

		None => crate::Runtime::Root::Fn::Fn()?,
	};

	// `--Check` is read-only and refuses stale facts with the regeneration
	// instruction; a generating run refreshes stale facts first.
	match Check {
		true => {
			crate::Facts::Ensure::Check(&Root)
				.map_err(crate::Runtime::Error::Enum::Refused)?;
		},

		false => {
			crate::Facts::Ensure::Auto(&Root)
				.map_err(crate::Runtime::Error::Enum::Refused)?;
		},
	}

	let Options = crate::KnowledgeDCE::Run::Options {
		Write:!Check,

		Services:!NoServices,
	};

	let Result = crate::KnowledgeDCE::Run::Fn(&Root, &Options)
		.map_err(crate::Runtime::Error::Enum::Refused)?;

	let Freshness = match Check {
		true => crate::KnowledgeDCE::Check::Fn(&Root, &Result),

		false => {
			crate::KnowledgeDCE::Check::Freshness {
				Fresh:true,

				Problems:Vec::new(),
			}
		},
	};

	let Failed:Vec<&crate::KnowledgeDCE::Validate::Invariant> =
		Result.Invariants.iter().filter(|Each| !Each.Ok).collect();

	let Passed = Failed.is_empty() && Freshness.Fresh;

	if let Some(Out) = Out {
		let Out = match Out.is_absolute() {
			true => Out,

			false => std::env::current_dir()?.join(Out),
		};

		if let Some(Parent) = Out.parent() {
			std::fs::create_dir_all(Parent)?;
		}

		std::fs::write(&Out, Result.Texts.Plan.as_bytes())?;
	}

	if Profile.is_some() || Variant.is_some() {
		let (Kind, Key) = match &Variant {
			Some(Key) => ("variant", Key.clone()),

			None => ("profile", Profile.clone().unwrap_or_default()),
		};

		let Decision = match &Variant {
			Some(Key) => {
				Result
					.Plan
					.get("Variants")
					.and_then(|Each| Each.get(Key))
					.cloned()
			},

			None => {
				Result
					.Plan
					.get("Profiles")
					.and_then(|Each| Each.get(&Key))
					.cloned()
			},
		};

		match Decision {
			Some(Decision) => {
				print!("{}", crate::KnowledgeDCE::JSON::Pretty(&Decision));
			},

			None => {
				eprintln!("unknown {Kind} '{Key}'");

				std::process::exit(1);
			},
		}

		return Ok(());
	}

	let Counts = Result
		.Certificate
		.get("Metadata")
		.and_then(|Each| Each.get("Counts"))
		.cloned()
		.unwrap_or(serde_json::Value::Null);

	if JSON {
		let Report =
			crate::KnowledgeDCE::Report::Fn(&Result, &Freshness, Check);

		print!("{}", crate::KnowledgeDCE::JSON::Pretty(&Report));
	} else {
		println!(
			"knowledge-dce {} ({})",
			match Passed {
				true => "PASS",

				false => "FAIL",
			},
			match Check {
				true => "freshness check",

				false => "generate",
			}
		);

		for Stage in &Result.Stages {
			println!(
				"  stage {:<10} key={} digest={}",
				Stage.Name,
				Stage.Key.chars().take(12).collect::<String>(),
				Stage.Digest.chars().take(12).collect::<String>()
			);
		}

		let Field = |Name:&str| -> String {
			match Counts.get(Name) {
				Some(serde_json::Value::String(Each)) => Each.clone(),

				Some(Each) => Each.to_string(),

				None => "null".to_string(),
			}
		};

		println!(
			"  profiles={} variants={} capabilities={} sharedDefines={} definesPerProfile={} routePrefixes={} pinned={}",
			Field("Profiles"),
			Field("Variants"),
			Field("Capabilities"),
			Field("SharedDefines"),
			Field("DefinesPerProfile"),
			Field("RoutePrefixes"),
			Field("PinnedPrefixes")
		);

		match Result.Plan.get("Services").filter(|Each| Each.is_object()) {
			Some(Services) => {
				let Ok_Flag = Services
					.get("Ok")
					.and_then(serde_json::Value::as_bool)
					.unwrap_or(false);

				let Len = |Name:&str| -> usize {
					Services
						.get(Name)
						.and_then(serde_json::Value::as_array)
						.map(Vec::len)
						.unwrap_or(0)
				};

				println!(
					"  services: {} warnings={} zeroDependent={} witnessModules={} disabledImpact={}",
					match Ok_Flag {
						true => "ok",

						false => "FAIL",
					},
					Services
						.get("WarningCount")
						.and_then(serde_json::Value::as_u64)
						.unwrap_or(0),
					Len("Unused"),
					Len("DisabledModules"),
					Len("DisabledImpact")
				);
			},

			None => println!("  services: skipped"),
		}

		for Invariant in &Result.Invariants {
			println!(
				"  [{}] {}: {}",
				match Invariant.Ok {
					true => "ok",

					false => "FAIL",
				},
				Invariant.ID,
				Invariant.Detail
			);
		}

		if Check {
			for Problem in &Freshness.Problems {
				println!("  [stale] {Problem}");
			}
		} else {
			let Changed:Vec<&str> = [
				("Plan", Result.Written.Plan),
				("Certificate", Result.Written.Certificate),
				("RouteDispatch", Result.Written.RouteDispatch),
				("State", Result.Written.State),
			]
			.into_iter()
			.filter(|(_, Written)| *Written)
			.map(|(Name, _)| Name)
			.collect();

			match Changed.is_empty() {
				true => println!("  artifacts unchanged"),

				false => println!("  wrote: {}", Changed.join(", ")),
			}
		}
	}

	if !Passed {
		std::process::exit(1);
	}

	Ok(())
}

use crate::Runtime::{Error::Result::Type, Root};
