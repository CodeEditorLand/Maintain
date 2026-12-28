//! # Build::Resolution::Route::Preset::Presets: Wind route presets (the `LandRoute` names other than `R1`..`R43`).

/// The authored fallback for Wind route presets (the `LandRoute` names other
/// than `R1`..`R43`).
///
/// Kept for the case where Wind's `RoutePresets.ts` cannot be read; `List`
/// derives the live set from that source table when it is available.
pub const Const:&[&str] = &[
	"Server",

	"Static",

	"Sidecar",

	"Bundled",

	"IPC",

	"Remote",

	"Legacy",

	"Embedded",

	"Minimal",

	"Headless",

	"Worker",

	"Offline",

	"VinegRPC",

	"VinegRPCWeb",

	"SkyVinegRPCWeb",

	"BundledVinegRPCWeb",

	"WorkerVinegRPCWeb",
];

/// Wind's route preset table, relative to the Land root.
const WIND_ROUTE_PRESETS:&str =
	"Element/Wind/Source/Configuration/Route/Value/RoutePresets.ts";

/// The Wind route preset names, sorted.
///
/// Derived from Wind's `RoutePresets.ts` (`const Value` keys) when the source
/// is readable; otherwise falls back to the authored [`Const`] list.
pub fn List() -> &'static [String] {

	static LIST:OnceLock<Vec<String>> = OnceLock::new();

	LIST.get_or_init(|| {
		match crate::Runtime::Root::Fn::Fn()
			.ok()
			.and_then(|LandRoot| {
				std::fs::read_to_string(LandRoot.join(WIND_ROUTE_PRESETS)).ok()
			})
			.and_then(|Text| Names(&Text))

		{
			Some(Names) => Names,

			None => Const.iter().map(|Each| (*Each).to_string()).collect(),
		}
	})
	.as_slice()
}

/// Parse the top-level preset keys from Wind's `RoutePresets.ts` text.
///
/// A key is a one-tab-indented `Name: {` entry inside the `const Value`
/// object; nested row fields are indented further and ignored. Returns `None`
/// when the table cannot be located or carries no keys.
fn Names(Text:&str) -> Option<Vec<String>> {

	let mut Started = false;

	let mut Out:Vec<String> = Vec::new();

	for Line in Text.lines() {
		if !Started {
			if Line.trim_start().starts_with("const Value")

				&& Line.contains('=')

			{
				Started = true;
			}

			continue;
		}

		if Line.starts_with("};") {
			break;
		}

		let Some(Trimmed) = Line.strip_prefix('\t') else {
			continue;
		};

		if Trimmed.starts_with('\t') {
			continue;
		}

		let Some((Key, Rest)) = Trimmed.split_once(':') else {
			continue;
		};

		if !Rest.trim_start().starts_with('{') {
			continue;
		}

		let Key = Key.trim().trim_matches('"').trim_matches('\'');

		if Key.is_empty()

			|| !Key
				.chars()
				.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')

		{
			continue;
		}

		if !Out.iter().any(|Each| Each == Key) {
			Out.push(Key.to_string());
		}
	}

	match Out.is_empty() {
		true => None,

		false => {
			Out.sort();

			Some(Out)
		},
	}
}

#[cfg(test)]
mod Tests {
	use super::*;

	/// Only the top-level preset keys are read, in sorted order.
	#[test]
	fn ReadsTopLevelPresetKeys() {
		assert_eq!(
			Names(concat!(
				"const Value: Readonly<Record<string, MappingRow>> = {\n",

				"\tBundled: {\n",

				"\t\tCompile: [\"Static\", \"ExtensionHost\"],\n",

				"\t\tShell: \"Tauri\",\n",

				"\t},\n",

				"\n",

				"\tWorkerVinegRPCWeb: {\n",

				"\t\tNested: {\n",

				"\t\t\tInner: \"ignored\",\n",

				"\t\t},\n",

				"\t},\n",

				"};\n",

				"\n",

				"export default Value;\n",
			)),

			Some(vec![
				String::from("Bundled"),

				String::from("WorkerVinegRPCWeb")
			])
		);
	}

	/// Text without the `const Value` table yields `None` so the fallback runs.
	#[test]
	fn RefusesMissingTable() {
		assert_eq!(Names("export default {};\n"), None);
	}
}

use std::{path::Path, sync::OnceLock};

use crate::{
	Build::Resolution::Route::{
		Output::{Env_Pairs::Fn as Env_Pairs, Summary::Fn as Summary},
		Overlay::{
			All_Overlays::Fn as All_Overlays,
			For_Overlay::Fn as For_Overlay,
			Resolve_Overlay::Fn as Resolve_Overlay,
		},
		Parse::{
			Block::Fn as Block,
			EXTRA_PROFILES::Const as EXTRA_PROFILES,
			Entries::Fn as Entries,
			RECORD::Const as RECORD,
			Strings::Fn as Strings,
			Strip_Comments::Fn as Strip_Comments,
			Tables::Fn as Tables,
		},
		Preset::{
			Preset_Row::Fn as Preset_Row,
			Preset_Wind_Route::Fn as Preset_Wind_Route,
			Rest_Of::Fn as Rest_Of,
			Route_Of::Fn as Route_Of,
			Shell_Routes::Fn as Shell_Routes,
			Shells::Fn as Shells,
		},
		Profile::{
			All_Profiles::Fn as All_Profiles,
			For_Profile::Fn as For_Profile,
			Is_Bundled_Profile::Fn as Is_Bundled_Profile,
			Row_Of::Fn as Row_Of,
		},
		Shell::{
			AUTHORED_ROUTES::Const as AUTHORED_ROUTES,
			AUTHORED_SHELLS::Const as AUTHORED_SHELLS,
			ROUTE_SHELL_FACT_PATHS::Const as ROUTE_SHELL_FACT_PATHS,
			Route_Shell_Fact::Fn as Route_Shell_Fact,
			Route_Shell_Fact_Cache::Static as ROUTE_SHELL_FACT,
			SHELL_ROUTES::Static as SHELL_ROUTES,
			SHELLS::Static as SHELLS,
		},
		Table::{
			Overlay::Struct as Overlay,
			Overlay_Row::Struct as Overlay_Row,
			Preset::Struct as Preset,
			Profile::Struct as Profile,
			Route_Row::Struct as Route_Row,
			Tables::Struct as Tables,
		},
	},
	Runtime::Error::{Enum, Result::Type},
};

use self::Const as Presets;
