//! # FeatureCore::Render::Render_Runtime_TS: one public FeatureCore projection renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `FeatureCore::Render::Render_Runtime_TS` definition and body verbatim; sibling calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `FeatureCore::Render` router; behavior and rendered bytes are unchanged.

/// Render the Common TypeScript runtime capability API.
///
/// The exported profile maps derive in the template from one compact
/// `ProfileRows` table: each row names a profile once and references the shared
/// string, kind, Cargo feature, capability and feature-set tables by index.
pub fn Fn(Core: &Core) -> String {
	let mut Feature_IDs: Vec<String> = Vec::new();

	for Each in &Core.Features {
		if !Feature_IDs.contains(&Each.ID) {
			Feature_IDs.push(Each.ID.clone());
		}
	}

	let mut Feature_Name_Rows = String::new();

	for Each in &Feature_IDs {
		let _ = write!(Feature_Name_Rows, "\t{},\n", R(Each));
	}

	let mut Feature_ID_Index: BBTreeMap<String, usize> = BBTreeMap::new();

	for (Index, Each) in Feature_IDs.iter().enumerate() {
		Feature_ID_Index.insert(Each.clone(), Index);
	}

	let mut Cargo_Feature_Values: Vec<Vec<usize>> = Vec::new();

	let mut Cargo_Feature_Index: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Capability_Values: Vec<Vec<(String, String)>> = Vec::new();

	let mut Capability_Index: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Feature_Values: Vec<Vec<usize>> = Vec::new();

	let mut Feature_Set_Index: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Kind_Values: Vec<(String, String, String, String)> = Vec::new();

	let mut Kind_Index: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Strings: Vec<String> = Vec::new();

	let mut String_Index: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Profile_Rows = String::new();

	let mut Profile_Name_Entries = String::new();

	let mut Name_Rule = true;

	for Snapshot in &Core.Profiles {
		let Expected = if Snapshot.Reactor {
			format!("{}-reactor", Snapshot.Base)
		} else {
			Snapshot.Base.clone()
		};

		if Snapshot.Profile != Expected {
			Name_Rule = false;

			break;
		}
	}

	for Snapshot in &Core.Profiles {
		let Cargo_Features: Vec<usize> = Snapshot
			.CargoFeatures
			.iter()
			.map(|Each| {
				Feature_Index_Of(&Feature_ID_Index, &Snapshot.Profile, Each)
			})
			.collect();

		let Cargo_Feature_Key = Cargo_Features
			.iter()
			.map(|Each| Each.to_string())
			.collect::<Vec<String>>()
			.join("\u{1}");

		let Cargo_Feature_Ref =
			match Cargo_Feature_Index.get(&Cargo_Feature_Key) {
				Some(Index) => *Index,

				None => {
					let Index = Cargo_Feature_Values.len();

					Cargo_Feature_Values.push(Cargo_Features);

					Cargo_Feature_Index.insert(Cargo_Feature_Key, Index);

					Index
				},
			};

		let Capability_Rows: Vec<(String, String)> = Snapshot
			.Capabilities
			.iter()
			.map(|(Key, Value)| (Key.clone(), Value.clone()))
			.collect();

		let Capability_Key = Capability_Rows
			.iter()
			.map(|(Key, Value)| format!("{Key}={Value}"))
			.collect::<Vec<String>>()
			.join("\u{1}");

		let Capability_Ref = match Capability_Index.get(&Capability_Key) {
			Some(Index) => *Index,

			None => {
				let Index = Capability_Values.len();

				Capability_Values.push(Capability_Rows);

				Capability_Index.insert(Capability_Key, Index);

				Index
			},
		};

		let Enabled: Vec<usize> = Snapshot
			.Features
			.iter()
			.filter(|Each| Each.Enabled)
			.map(|Each| {
				Feature_Index_Of(&Feature_ID_Index, &Snapshot.Profile, &Each.ID)
			})
			.collect();

		let Enabled_Key = Enabled
			.iter()
			.map(|Each| Each.to_string())
			.collect::<Vec<String>>()
			.join("\u{1}");

		let Enabled_Ref = match Feature_Set_Index.get(&Enabled_Key) {
			Some(Index) => *Index,

			None => {
				let Index = Feature_Values.len();

				Feature_Values.push(Enabled);

				Feature_Set_Index.insert(Enabled_Key, Index);

				Index
			},
		};

		let Kind_Key = format!(
			"{}\u{1}{}\u{1}{}\u{1}{}",
			Snapshot.Shell,
			Snapshot.Workbench,
			Snapshot.ExtensionHost,
			Snapshot.Transport
		);

		let Kind_Ref = match Kind_Index.get(&Kind_Key) {
			Some(Index) => *Index,

			None => {
				let Index = Kind_Values.len();

				Kind_Values.push((
					Snapshot.Shell.clone(),
					Snapshot.Workbench.clone(),
					Snapshot.ExtensionHost.clone(),
					Snapshot.Transport.clone(),
				));

				Kind_Index.insert(Kind_Key, Index);

				Index
			},
		};

		let Base_Ref =
			Intern_String(&mut Strings, &mut String_Index, &Snapshot.Base);

		let Flavor_Ref =
			Intern_String(&mut Strings, &mut String_Index, &Snapshot.Flavor);

		let Cargo_Profile_Ref = Intern_String(
			&mut Strings,
			&mut String_Index,
			&Snapshot.CargoProfile,
		);

		let _ = write!(Profile_Name_Entries, "\t{},\n", R(&Snapshot.Profile));

		let _ = write!(
			Profile_Rows,
			"\t[{}, {}, {}, {}, {}, {}, {}, {}],\n",
			Base_Ref,
			Flavor_Ref,
			u8::from(Snapshot.Reactor),
			Kind_Ref,
			Cargo_Profile_Ref,
			Cargo_Feature_Ref,
			Capability_Ref,
			Enabled_Ref,
		);
	}

	let Profile_Name_Rows = if Name_Rule {
		String::new()
	} else {
		format!(
			"const ProfileNameRows: readonly string[] = [\n{}];\n\n",
			Profile_Name_Entries
		)
	};

	let mut Profile_Kind_Rows = String::new();

	for (Shell, Workbench, Extension_Host, Transport) in &Kind_Values {
		let Shell_Ref = Intern_String(&mut Strings, &mut String_Index, Shell);

		let Workbench_Ref =
			Intern_String(&mut Strings, &mut String_Index, Workbench);

		let Extension_Host_Ref =
			Intern_String(&mut Strings, &mut String_Index, Extension_Host);

		let Transport_Ref =
			Intern_String(&mut Strings, &mut String_Index, Transport);

		let _ = write!(
			Profile_Kind_Rows,
			"\t[{}, {}, {}, {}],\n",
			Shell_Ref, Workbench_Ref, Extension_Host_Ref, Transport_Ref
		);
	}

	let mut Cargo_Feature_Rows = String::new();

	for Values in &Cargo_Feature_Values {
		Cargo_Feature_Rows.push_str("\t[");

		for (Value_Index, Each) in Values.iter().enumerate() {
			if Value_Index > 0 {
				Cargo_Feature_Rows.push_str(", ");
			}

			let _ = write!(Cargo_Feature_Rows, "{Each}");
		}

		Cargo_Feature_Rows.push_str("],\n");
	}

	let mut Profile_Capability_Rows = String::new();

	for Values in &Capability_Values {
		Profile_Capability_Rows.push_str("\t[");

		for (Index, Capability) in Core.Capabilities.iter().enumerate() {
			if Index > 0 {
				Profile_Capability_Rows.push_str(", ");
			}

			let Value =
				match Values.iter().find(|(Key, _)| Key == &Capability.Name) {
					Some((_, Value)) => Value.as_str(),

					None => {
						panic!(
							"profile capability set is missing capability `{}`",
							Capability.Name
						)
					},
				};

			let Value_Index = match Capability
				.Values
				.iter()
				.position(|Allowed| Allowed.as_str() == Value)
			{
				Some(Position) => Position,

				None => {
					panic!(
						"profile capability `{}` value `{}` is not allowed by the registry",
						Capability.Name, Value
					)
				},
			};

			let _ = write!(Profile_Capability_Rows, "{Value_Index}");
		}

		Profile_Capability_Rows.push_str("],\n");
	}

	let mut Capability_Order: Vec<usize> =
		(0..Core.Capabilities.len()).collect();

	Capability_Order.sort_by(|Left, Right| {
		Core.Capabilities[*Left].Name.cmp(&Core.Capabilities[*Right].Name)
	});

	let mut Capability_Order_Text = String::new();

	for (Index, Each) in Capability_Order.iter().enumerate() {
		if Index > 0 {
			Capability_Order_Text.push_str(", ");
		}

		let _ = write!(Capability_Order_Text, "{Each}");
	}

	let mut Profile_Feature_Rows = String::new();

	for Values in &Feature_Values {
		Profile_Feature_Rows.push_str("\t[");

		for (Value_Index, Each) in Values.iter().enumerate() {
			if Value_Index > 0 {
				Profile_Feature_Rows.push_str(", ");
			}

			let _ = write!(Profile_Feature_Rows, "{Each}");
		}

		Profile_Feature_Rows.push_str("],\n");
	}

	let mut Separator: Option<&str> = None;

	for Candidate in ["|", "~", "^", ";", ":", ","] {
		if Strings.iter().all(|Each| !Each.contains(Candidate)) {
			Separator = Some(Candidate);

			break;
		}
	}

	let Profile_Strings = match Separator {
		Some(Used) if !Strings.is_empty() => {
			format!("{}.split({})", R(&Strings.join(Used)), R(Used))
		},

		_ => {
			let mut Out = String::from("[\n");

			for Each in &Strings {
				let _ = write!(Out, "\t{},\n", R(Each));
			}

			Out.push(']');

			Out
		},
	};

	let Name_Helper = if Name_Rule {
		"const ProfileNameOf = (Row: (typeof ProfileRows)[number], _Index: number): string => ProfileStrings[Row[0]]! + (Row[2] === 1 ? \"-reactor\" : \"\");\n\n"
	} else {
		"const ProfileNameOf = (_Row: (typeof ProfileRows)[number], Index: number): string => ProfileNameRows[Index]!;\n\n"
	};

	let Name_Expression = "ProfileNameOf(Row, Index)";

	let Schema_Text = Core.Schema.as_str();

	let Schema = R(&Core.Schema);

	let Version = R(Contract::Version);

	let Profile_Count = Core.Profiles.len().to_string();

	let Feature_Count = Core.Features.len().to_string();

	let Capability_Count = Core.Capabilities.len().to_string();

	::Generator::Render::Template::Fill(
		include_str!("TypeScriptRuntime.template"),
		&[
			("CLASSIFICATION", ::FeatureCore::Model::Runtime_Classification),
			("SCHEMA_TEXT", Schema_Text),
			("SCHEMA", Schema.as_str()),
			("VERSION", Version.as_str()),
			("PROFILE_COUNT", Profile_Count.as_str()),
			("FEATURE_COUNT", Feature_Count.as_str()),
			("CAPABILITY_COUNT", Capability_Count.as_str()),
			("FEATURE_NAME_ROWS", Feature_Name_Rows.as_str()),
			("PROFILE_STRINGS", Profile_Strings.as_str()),
			("PROFILE_KIND_ROWS", Profile_Kind_Rows.as_str()),
			("CARGO_FEATURE_ROWS", Cargo_Feature_Rows.as_str()),
			("PROFILE_CAPABILITY_ROWS", Profile_Capability_Rows.as_str()),
			("CAPABILITY_ORDER", Capability_Order_Text.as_str()),
			("PROFILE_FEATURE_ROWS", Profile_Feature_Rows.as_str()),
			("PROFILE_ROWS", Profile_Rows.as_str()),
			("PROFILE_NAME_ROWS", Profile_Name_Rows.as_str()),
			("PROFILE_NAME_HELPER", Name_Helper),
			("PROFILE_NAME", Name_Expression),
		],
	)
}


use super::R::Fn as R;
use super::Intern_String::Fn as Intern_String;
use super::Feature_Index_Of::Fn as Feature_Index_Of;

use std::fmt::Write as _;
use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::FeatureCore::Model::{
	Core,
	FeatureDef,
	FeatureRow,
	FeatureSnapshot,
	Policy,
};

use super::super::{Contract, Resolve};
