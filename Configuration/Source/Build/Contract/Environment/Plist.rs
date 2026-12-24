//! # Build::Contract::Environment::Plist: collect the bundle's variables
//!
//! ## Contract
//!
//! - `Fn() -> BBTreeMap<String, String>`: reads the first existing of
//!   `.env.Land` and `.env.Land.Sample`, skips blank and `#` lines and drops
//!   the keys in `Common::Environment::Keys::PlistSkip::Const` (`CargoFeatures`,
//!   `CocoonTierDefine`, `NODE_ENV`), then supplements `Trace`, `Record`,
//!   `Inspect` and `Disable` from the process environment when absent.
//! - `MUST` the first file that exists be the only file read.
//! - `MUST` a key already supplied by the file keep the file's value.
//!
//! ## Limits
//!
//! - Does not report a read failure; a failed read of the first existing file
//!   is ignored and no later source is tried.
//! - Does not strip inline comments or parse quoting beyond trimming matching
//!   outer quotes.
//! - Does not report a missing file; it returns the switches the process
//!   environment supplies.
//! - Does not own the skipped-key vocabulary; `Common::Environment::Keys` owns
//!   it.
//!
//! Implementation detail: `LandTraceEnvironmentVariable`,
//! `LandRecordEnvironmentVariable`, `LandInspectEnvironmentVariable`
//! and `LandDisableEnvironmentVariable` are the four switch names this
//! collector alone reads.

/// Collect the environment entries suitable for `LSEnvironment`.
pub fn Fn() -> BBTreeMap<String, String> {
	let mut EnvironmentVariables = BBTreeMap::new();

	// Build-time keys that must not leak into the bundle.
	let SkipKeys = Common::Environment::Keys::PlistSkip::Const;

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

pub mod LandTraceEnvironmentVariable;
pub mod LandRecordEnvironmentVariable;
pub mod LandInspectEnvironmentVariable;
pub mod LandDisableEnvironmentVariable;

use std::{env, fs, path::PathBuf};
use bbtree::unsync::BBTreeMap;
use Evidential::Record::Word::Enum::Enum as Word;
use crate::Runtime::Report;

use crate::Build::Contract::Environment::Plist::LandTraceEnvironmentVariable::Const as LandTraceEnvironmentVariable;
use crate::Build::Contract::Environment::Plist::LandRecordEnvironmentVariable::Const as LandRecordEnvironmentVariable;
use crate::Build::Contract::Environment::Plist::LandInspectEnvironmentVariable::Const as LandInspectEnvironmentVariable;
use crate::Build::Contract::Environment::Plist::LandDisableEnvironmentVariable::Const as LandDisableEnvironmentVariable;
