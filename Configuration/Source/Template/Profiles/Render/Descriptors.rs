//! # Template::Profiles::Render::Descriptors: render the generated per-profile Rust descriptor table

/// Render the per-profile descriptor table consumed by
/// `Build::Resolution::Profile_Descriptor`.
pub fn Fn(Profiles:&[Resolved]) -> String {

	let mut Out = String::new();

	Out.push_str(&format!("{}\n", Provenance().Hash_Banner()));

	Out.push_str(
		"// Source tables: Element/Common/Configuration/Source/Domain/Route/Presets.rs,\n",
	);

	Out.push_str(
		"// .config/land/generated/pairings.toml and the generated profile environments.\n",
	);

	Out.push_str(&format!(
		"pub(crate) const Const:[super::Descriptor; {}] = [\n",

		Profiles.len()
	));

	for Profile in Profiles {
		Out.push_str("\tsuper::Descriptor {\n");

		Out.push_str(&format!("\t\tName:{},\n", Quote(&Profile.Name)));

		Out.push_str(&format!("\t\tBase:{},\n", Quote(&Profile.Base)));

		Out.push_str(&format!("\t\tReactor:{},\n", Profile.Reactor));

		Out.push_str(&format!(
			"\t\tCargo_Profile:{},\n",

			Quote(&Profile.Cargo_Profile)
		));

		Out.push_str(&format!("\t\tPreset:{},\n", Quote(&Profile.Preset)));

		Out.push_str(&format!("\t\tShell:{},\n", Quote(&Profile.Shell)));

		Out.push_str(&format!(
			"\t\tWorkbench:{},\n",

			Quote(&Profile.Workbench)
		));

		Out.push_str(&format!(
			"\t\tExtensionHost:{},\n",

			Quote(&Profile.ExtensionHost)
		));

		Out.push_str(&format!(
			"\t\tTransport:{},\n",

			Quote(&Profile.Transport)
		));

		Out.push_str(&format!(
			"\t\tPreset_Compile:{},\n",

			Quote(&Profile.Preset_Compile)
		));

		Out.push_str(&format!(
			"\t\tLandRoute:{},\n",

			Quote(&Profile.LandRoute)
		));

		Out.push_str(&format!("\t\tVariant:{},\n", Quote(&Profile.Variant)));

		Out.push_str(&format!("\t\tPack:{},\n", Quote(&Profile.Pack)));

		Out.push_str(&format!("\t\tBoot:{},\n", Profile.Boot));

		Out.push_str(&format!("\t\tProduct:{},\n", Quote(&Profile.Product)));

		Out.push_str(&format!("\t\tFlavor:{},\n", Quote(&Profile.Flavor)));

		Out.push_str(&format!("\t\tIcon:{},\n", Quote(&Profile.Icon)));

		Out.push_str(&format!(
			"\t\tRoute_Features:{},\n",

			Str_Array(&Profile.Route_Features)
		));

		Out.push_str(&format!("\t\tDevLog:{},\n", Profile.DevLog));

		Out.push_str(&format!(
			"\t\tFeatures:{},\n",

			Owned_Array(&Profile.Features)
		));

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n");

	for (Index, Profile) in Profiles.iter().enumerate() {
		let Name = &Profile.Name;

		for (Predicate, Message) in [
			(
				"Name_Reactor_Consistent",

				"name/base/reactor/icon/ReactorBackend invariant failed",
			),

			(
				"Feature_Composition_Consistent",

				"canonical FeatureCore + ReactorBackend(reactor only) + RestReactorBuild(Rest-kind reactor only) + DevLog feature composition failed",
			),

			(
				"Route_Gates_Consistent",

				"Route_Features runtime adapter disagrees with Shell/Workbench/ExtensionHost/Transport route branch rules",
			),

			(
				"Host_Consistent",

				"Shell/Workbench/Transport/Variant/Product/Pack/Boot host mapping failed",
			),

			(
				"Tauri_Consistent",

				"Tauri-shell profile must use Mountain or Bundled/Workbench variant and Tauri packaging",
			),

			(
				"Electron_Consistent",

				"Electron-compat shell profile (legacy label on Tauri) must map to Desktop/ElectronIPC/ServerNode/Product Desktop/Variant Electron",
			),

			(
				"Rest_Reactor_Consistent",

				"Rest-kind Browser/Node -reactor profile must select RestReactorBuild exactly once",
			),
		] {
			Out.push_str(&format!(
				"const _: () = assert!(super::Invariants::{Predicate}(&Const[{Index}]), \"profile `{Name}`: {Message}\");\n"
			));
		}
	}

	Out
}

/// Quote one Rust string literal.
fn Quote(Value:&str) -> String {

	format!("\"{}\"", Value.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Render a Rust slice of borrowed string literals.
fn Str_Array(Items:&[&str]) -> String {

	if Items.is_empty() {
		return "&[]".to_string();
	}

	let Rendered:Vec<String> = Items.iter().map(|Each| Quote(Each)).collect();

	format!("&[{}]", Rendered.join(", "))
}

/// Render a Rust slice of owned strings as string literals.
fn Owned_Array(Items:&[String]) -> String {

	let Refs:Vec<&str> = Items.iter().map(String::as_str).collect();

	Str_Array(&Refs)
}

use super::super::{Provenance, Resolve::Resolved};
