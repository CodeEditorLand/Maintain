//! # Test::Telemetry: the tree-shake check over built output
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <Targets>, <DryRun>) -> Type<()>`: scans built binaries
//!   (`mountain`) and JavaScript bundles (`sky`, `worker`) for six forbidden
//!   telemetry names; an empty `Targets` defaults to `mountain`, `cocoon`,
//!   `sky` and `worker`.
//! - `MUST` treat a missing output as a skip, not a failure (mechanism: `Probe`
//!   returns `None` and `Bundle` returns `(0, 0)`).
//! - `MUST NOT` build anything: the scan reads only bytes already on disk.
//! - Refuses a surviving forbidden name: returns `Enum::Refused` counting the
//!   failed outputs (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not handle a target outside `mountain`, `sky` and `worker`; `cocoon`
//!   from the default list and any other name print a warning and are not
//!   scanned.
//! - Does not scan `.map` files or `.js` files inside `node_modules` and
//!   `Documentation`.
//! - Under `DryRun` it prints the planned inspection and reports no hits.
//!
//! Implementation detail: `Patterns`, `Binaries`, `Probe`, `Bundle`, `Hits`
//! and `Lines` are the scan's own, used only by `Fn`.

pub mod Config;

pub mod Match;

pub mod Scan;

/// Scan every chosen consumer and fail when a forbidden name survives.
///
/// # Errors
///
/// Returns `Enum::IO` when a chosen file cannot be read, and `Enum::Refused`
/// when any scanned output contains a forbidden name.
pub fn Fn(
	LandRoot: &Path,

	Targets: &[String],

	DryRun: bool,
) -> ErrorResultType<()> {
	let Chosen: Vec<String> = match Targets.is_empty() {
		true => {
			["mountain", "cocoon", "sky", "worker"]
				.iter()
				.map(|Each| Each.to_string())
				.collect()
		},

		false => Targets.to_vec(),
	};

	println!(
		"telemetry\tforbidden\tposthog|phc_|i.posthog.com|/v1/traces|/capture/\
		 |land:"
	);

	let mut Checked = Common::Notice::ContainerCount::Zero();

	let mut Failed = Common::Notice::ContainerCount::Zero();

	for Target in &Chosen {
		match Target.as_str() {
			"mountain" | "Mountain" => {
				for (Name, Relative) in
					crate::Test::Telemetry::Config::Binaries::Const
				{
					// Windows binaries carry `.exe`; the table names the crate
					// stem so the same row scans every host.
					let At = LandRoot.join(format!(
						"{Relative}{}",
						std::env::consts::EXE_SUFFIX
					));

					match crate::Test::Telemetry::Scan::Probe::Fn(&At, DryRun)?
					{
						Some(Hits) => {
							Checked += Common::Notice::ContainerCount::One();

							match Hits.is_empty() {
								true => println!("  pass\t{}", Name),

								false => {
									Failed +=
										Common::Notice::ContainerCount::One();

									println!(
										"  fail\t{}\t{} symbols",
										Name,
										Hits.len()
									);

									for Hit in Hits.iter().take(20) {
										println!("         {}", Hit);
									}
								},
							}
						},

						None => {
							println!(
								"  skip\t{}\tnot built\t{}",
								Name,
								At.display()
							);
						},
					}
				}
			},

			"sky" | "Sky" => {
				let (Each, Fail) = crate::Test::Telemetry::Scan::Bundle::Fn(
					"Sky",
					&LandRoot.join("Element/Sky/Target/Static"),
					DryRun,
				)?;

				Checked += Each;

				Failed += Fail;
			},

			"worker" | "Worker" => {
				let (Each, Fail) = crate::Test::Telemetry::Scan::Bundle::Fn(
					"Worker",
					&LandRoot.join("Element/Worker/Target"),
					DryRun,
				)?;

				Checked += Each;

				Failed += Fail;
			},

			Other => println!("  warn\tunknown target\t{}", Other),
		}
	}

	println!(
		"summary\t{}\tchecked\t{}\tfailed",
		Checked.Value(),
		Failed.Value()
	);

	match Failed == Common::Notice::ContainerCount::Zero() {
		true => Ok(()),

		false => {
			Err(RuntimeErrorEnum::Refused(format!(
				"{} output(s) contain forbidden telemetry",
				Failed.Value()
			)))
		},
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
