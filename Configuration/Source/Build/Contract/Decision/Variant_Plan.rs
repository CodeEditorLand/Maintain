//! # Build::Contract::Decision::Variant_Plan: The Rest shims and Sky overlays for one variant, in application order.

/// The Rest shims and Sky overlays for one variant, in application order.
pub(crate) fn Fn(Variant:&str) -> (Vec<String>, Vec<String>) {
	let Shims:&[&str] = match Variant {
		"electron" => &["rest-payload", "electron-ipc"],

		_ => &["rest-payload"],
	};

	let Overlays:&[&str] = match Variant {
		"electron" => {
			&[
				"nls",
				"telemetry",
				"phase-advance",
				"wind-preload",
				"electron-bootstrap",
				"skybridge",
				"workers",
			]
		},

		_ => &["nls", "telemetry", "workers"],
	};

	(
		Shims.iter().map(|Each| (*Each).to_string()).collect(),
		Overlays.iter().map(|Each| (*Each).to_string()).collect(),
	)
}

use std::collections::{BTreeMap, HashMap};
use crate::Runtime::Error::{Enum, Result::Type};

use self::Fn as Variant_Plan;
use crate::Build::Contract::Decision::Struct as Struct;
use crate::Build::Contract::Decision::Resolve::Fn as Resolve;
use crate::Build::Contract::Decision::Env_Pairs::Fn as Env_Pairs;
use crate::Build::Contract::Decision::Summary::Fn as Summary;
use crate::Build::Contract::Decision::Normalize_Mode::Fn as Normalize_Mode;
use crate::Build::Contract::Decision::Normalize_Variant::Fn as Normalize_Variant;
