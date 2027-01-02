//! # Template::Profiles::Render::Descriptors: render the generated per-profile Rust descriptor table

/// Render the per-profile descriptor table consumed by
/// `Build::Resolution::Profile_Descriptor`.
pub fn Fn(Profiles: &[Resolved]) -> String {
	let mut Out = String::new();

	let _ = write!(Out, "{}\n", Provenance().Banner(false));

	Out.push_str(
		"// Source tables: Element/Common/Configuration/Source/Domain/Route/Presets/Rows.rs,\n",
	);

	Out.push_str(
		"// .config/land/generated/pairings.toml and the generated profile environments.\n",
	);

	let _ = write!(
		Out,
		"pub(crate) const Const:[super::Descriptor; {}] = [\n",
		Profiles.len()
	);

	for Profile in Profiles {
		Out.push_str("\tsuper::Descriptor {\n");

		let _ = write!(
			Out,
			"\t\tName:{},\n",
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Profile.Name))
		);

		let _ = write!(
			Out,
			"\t\tBase:{},\n",
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Profile.Base))
		);

		let _ = write!(Out, "\t\tReactor:{},\n", Profile.Reactor);

		let _ = write!(
			Out,
			"\t\tCargo_Profile:{},\n",
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Profile.Cargo_Profile))
		);

		let _ = write!(
			Out,
			"\t\tPreset:{},\n",
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Profile.Preset))
		);

		let _ = write!(
			Out,
			"\t\tShell:{},\n",
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Profile.Shell))
		);

		let _ = write!(
			Out,
			"\t\tWorkbench:{},\n",
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Profile.Workbench))
		);

		let _ = write!(
			Out,
			"\t\tExtensionHost:{},\n",
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Profile.ExtensionHost))
		);

		let _ = write!(
			Out,
			"\t\tTransport:{},\n",
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Profile.Transport))
		);

		let _ = write!(
			Out,
			"\t\tPreset_Compile:{},\n",
			format!(
				"\"{}\"",
				Hosted::Escape::Rust::Fn(&Profile.Preset_Compile)
			)
		);

		let _ = write!(
			Out,
			"\t\tLandRoute:{},\n",
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Profile.LandRoute))
		);

		let _ = write!(
			Out,
			"\t\tVariant:{},\n",
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Profile.Variant))
		);

		let _ = write!(
			Out,
			"\t\tPack:{},\n",
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Profile.Pack))
		);

		let _ = write!(Out, "\t\tBoot:{},\n", Profile.Boot);

		let _ = write!(
			Out,
			"\t\tProduct:{},\n",
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Profile.Product))
		);

		let _ = write!(
			Out,
			"\t\tFlavor:{},\n",
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Profile.Flavor))
		);

		let _ = write!(
			Out,
			"\t\tIcon:{},\n",
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Profile.Icon))
		);

		let _ = write!(
			Out,
			"\t\tRoute_Features:{},\n",
			Str_Array(&Profile.Route_Features)
		);

		let _ = write!(Out, "\t\tDevLog:{},\n", Profile.DevLog);

		let _ =
			write!(Out, "\t\tFeatures:{},\n", Owned_Array(&Profile.Features));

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
			let _ = write!(
				Out,
				"const _: () = assert!(super::Invariants::{Predicate}(&Const[{Index}]), \"profile `{Name}`: {Message}\");\n"
			);
		}
	}

	Out
}

/// Render a Rust slice of borrowed string literals.
fn Str_Array(Items: &[&str]) -> String {
	if Items.is_empty() {
		return "&[]".to_string();
	}

	let mut Out = String::from("&[");

	for (Index, Each) in Items.iter().enumerate() {
		if Index > 0 {
			Out.push_str(", ");
		}

		Out.push_str(&format!("\"{}\"", Hosted::Escape::Rust::Fn(Each)));
	}

	Out.push(']');

	Out
}

/// Render a Rust slice of owned strings as string literals.
fn Owned_Array(Items: &[String]) -> String {
	let Refs: Vec<&str> = Items.iter().map(String::as_str).collect();

	Str_Array(&Refs)
}

use std::fmt::Write as _;

use super::super::{Provenance, Resolve::Resolved};
