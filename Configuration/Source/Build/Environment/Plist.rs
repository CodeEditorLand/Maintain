//! # Build::Environment::Plist: collect the bundle's variables
//!
//! ## What this is
//!
//! Reads `.env.Land` (or its sample) and supplements the four dev-control
//! switches from the current process environment, producing the map that
//! becomes `LSEnvironment` in `Info.plist`.
//!
//! ## Why it exists
//!
//! Every runtime-relevant variable - the product, tier and network values,
//! plus `Trace`, `Record`, `Inspect` and `Disable` - must be present when
//! the bundle starts from Finder. One collector means the bundle and the
//! shell cannot disagree about a value.
//!
//! ## What it refuses
//!
//! - A build-time flag in the bundle: `CargoFeatures`, `CocoonEsbuildDefine`
//!   and `NODE_ENV` are dropped.
//! - A later file winning: the first file that exists is the source.
//! - A comment as a variable: `#` lines are skipped.
//!
//! Implementation detail: `LandTraceEnvironmentVariable`,
//! `LandRecordEnvironmentVariable`, `LandInspectEnvironmentVariable`
//! and `LandDisableEnvironmentVariable` are the four switch names this
//! collector alone reads.

use std::{env, fs, path::PathBuf};

use bbtree::unsync::BBTreeMap;
use ::Evidential::Word;

use crate::Runtime::Report;

/// The variable carrying the trace switch.
const LandTraceEnvironmentVariable:&str = "Trace";

/// The variable carrying the record switch.
const LandRecordEnvironmentVariable:&str = "Record";

/// The variable carrying the inspect switch.
const LandInspectEnvironmentVariable:&str = "Inspect";

/// The variable carrying the disable switch.
const LandDisableEnvironmentVariable:&str = "Disable";

/// Collect the environment entries suitable for `LSEnvironment`.
pub fn Fn() -> BBTreeMap<String, String> {
	let mut EnvironmentVariables = BBTreeMap::new();

	// Build-time keys that must not leak into the bundle.
	let SkipKeys = ["CargoFeatures", "CocoonEsbuildDefine", "NODE_ENV"];

	// Primary source: the `.env.Land` file at the repository root.
	for Source in [".env.Land", ".env.Land.Sample"] {
		let Path = PathBuf::from(Source);

		match Path.exists() {
			true => {
				match fs::read_to_string(&Path) {
					Ok(Content) => {
						Report::Detail(
							Word::Note,
							&[&format!(
								"Loading LSEnvironment vars from {}",
								Source
							)],
						);

						for Line in Content.lines() {
							let Trimmed = Line.trim();

							match Trimmed.is_empty() || Trimmed.starts_with('#')
							{
								true => {
									continue;
								},

								false => {},
							}

							match Trimmed.split_once('=') {
								Some((Key, Value)) => {
									let CleanKey = Key.trim();

									let CleanValue = Value
										.trim()
										.trim_matches('"')
										.trim_matches('\'');

									match SkipKeys.contains(&CleanKey) {
										true => {
											continue;
										},

										false => {},
									}

									EnvironmentVariables.insert(
										CleanKey.to_string(),
										CleanValue.to_string(),
									);
								},

								None => {},
							}
						}
					},

					Err(_) => {},
				}

				break;
			},

			false => {},
		}
	}

	// Supplement the dev-control switches the user may have overridden
	// before invoking Maintain. Only add a key `.env.Land` did not carry.
	for Key in [
		LandTraceEnvironmentVariable,
		LandRecordEnvironmentVariable,
		LandInspectEnvironmentVariable,
		LandDisableEnvironmentVariable,
	] {
		match EnvironmentVariables.contains_key(Key) {
			true => {},

			false => {
				match env::var(Key) {
					Ok(Value) => {
						EnvironmentVariables.insert(Key.to_string(), Value);
					},

					Err(_) => {},
				}
			},
		}
	}

	EnvironmentVariables
}
