//! # Manual::Render: Topcoat-rendered Markdown for every manual page

use std::collections::BTreeMap;

use topcoat::{
	context::Cx,
	view::{Unescaped, View, view},
};

use crate::Manual::{
	Model::{Catalog, Dimensions, Flavor, IconEntry, Preset, Profile, Shell},
	Paths,
	Text,
};

/// Render the master index.
pub fn Index(Catalog:&Catalog) -> Result<String, String> {

	let Title = "Land Build Manual";

	let Icon = Icon_Image(
		Catalog,

		"default",

		"Assets/Icons",

		"Land build manual",

		128,
	);

	let mut Values = Common(Title, &Icon, "");

	Values.insert(
		String::from("Lead"),

		String::from(
			"This manual describes how to select, build, launch and reason about every Land build. It covers the build dimensions and the operating conditions they select, not the internal implementation of the editor.",
		),
	);

	Values.insert(
		String::from("Counts"),

		format!(
			"The current catalog contains **{}** route profiles, **{}** route presets, **{}** shell variants, **{}** flavor entries (four overlays plus Default), and **{}** icon variants.",

			Catalog.Profiles.len(),

			Catalog.Presets.len(),

			Catalog.Shells.len(),

			Catalog.Flavors.len(),

			Catalog.Icons.len()
		),
	);

	Values.insert(
		String::from("Summary"),

		format!(
			"Generated build manual covering {} profiles, {} presets, {} shells, {} flavor entries and {} icons.",

			Catalog.Profiles.len(),

			Catalog.Presets.len(),

			Catalog.Shells.len(),

			Catalog.Flavors.len(),

			Catalog.Icons.len()
		),
	);

	let Dimensions = Block(Table(
		&["Dimension", "Selection", "What it controls"],

		vec![
			vec![
				String::from("**Profile**"),

				Code("--Profile <name>"),

				String::from(
					"Route record: preset, `LandRoute`, `Variant`, `Pack`, `Boot`, `Product`, Cargo profile, Cargo features and environment.",
				),
			],

			vec![
				String::from("**Shell**"),

				Code("--Variant <name>"),

				String::from(
					"Shell page, workbench entry, shell flags, `Pack` and `Boot`, and the default flavor list.",
				),
			],

			vec![
				String::from("**Flavor**"),

				Code("--Flavor <name>"),

				String::from(
					"`.env.Land.<name>` overlay: tier routing, `ProductFlavor`, and pack/boot defaults.",
				),
			],

			vec![
				String::from("**Icon**"),

				String::from("resolved from the selection"),

				String::from(
					"One icon set per build identity: Default, RustOnly, NodeFirst, Full, Bundled or Embedded.",
				),
			],
		],
	));

	Values.insert(String::from("DimensionsTable"), Dimensions.clone());

	Values.insert(
		String::from("DimensionsProse"),

		String::from(
			"`RustOnly`, `NodeFirst` and `Full` are mutually exclusive tier flavors. `Bundled` is a packaging overlay and can be combined, for example `Full+Bundled`. A `Bundled/*` shell adds `Bundled` automatically. The profile's Route record remains authoritative for `LandRoute`, `Variant`, `Pack`, `Boot` and `Product` when a profile is named.",
		),
	);

	Values.insert(
		String::from("QuickStart"),

		Block(Code_Block(&[
			"# Inspect the resolved route without building",

			"Maintain Build ShowProfile <profile>",

			"",

			"# Full route-profile build",

			"Maintain Build --Profile <profile>",

			"",

			"# Inspect the resolved environment and build nothing",

			"Maintain Build --Profile <profile> --DryRun",

			"",

			"# Explicit shell and flavor; the profile Route record stays authoritative",

			"Maintain Build --Variant <shell> --Flavor <flavor> --Profile <profile>",

			"",

			"# Cargo-only alias for the route profile (Rust target only; no Tauri packaging)",

			"cargo land-<profile>",

			"",

			"# Cargo-only check alias",

			"cargo land-check-<profile>",
		])),
	);

	Values.insert(
		String::from("QuickStartProse"),

		String::from(
			"Debug profiles write to `Target/debug`; production and release profiles write to `Target/release`. A Tauri build launches from `Element/Mountain/Target/<level>/Mountain` (`.exe` on Windows), with bundles under `bundle/`. A server profile launches the Rest tree through `serve.js` when the Rest product is `Server`.",
		),
	);

	Values.insert(
		String::from("IconLegendProse"),

		String::from(
			"Every icon set is generated from `Element/Mountain/app-icon.svg` by the same icon generator the build uses. The full desktop set (PNG, ICO and ICNS) is published under `Assets/Icons/<key>/`.",
		),
	);

	let mut Icon_Rows:Vec<Vec<String>> = Vec::new();

	for Icon in &Catalog.Icons {
		Icon_Rows.push(vec![
			Icon_Image(
				Catalog,

				&Icon.Key,

				"Assets/Icons",

				&format!("{} icon", Icon.Label),

				32,
			),

			Code(&Icon.Key),

			Icon.Label.clone(),

			Code(&Icon.Accent),

			Link("icon.png", &format!("Assets/Icons/{}/icon.png", Icon.Key)),
		]);
	}

	let Icon_Legend =
		Block(Table(&["", "Key", "Label", "Accent", "Asset"], Icon_Rows));

	Values.insert(String::from("IconLegendTable"), Icon_Legend.clone());

	Values.insert(
		String::from("ProfilesProse"),

		format!(
			"All **{}** reachable route profiles. The per-profile pages record the route, dimensions, shell default flavor, icon, build commands, launch surface and resolved operating conditions.",

			Catalog.Profiles.len()
		),
	);

	Values.insert(
		String::from("ProfilesNote"),

		String::from(
			"A profile-only build uses the resolved profile environment. The shell's default flavor list is applied when you build through `--Variant` without `--Flavor`.",
		),
	);

	Values.insert(
		String::from("ProfilesLink"),

		String::from("- [Profile index](Profiles/README.md)"),
	);

	let mut Profile_Rows:Vec<Vec<String>> = Vec::new();

	for Profile in &Catalog.Profiles {
		Profile_Rows.push(vec![
			Icon_Image(
				Catalog,

				&Profile.IconKey,

				"Assets/Icons",

				&format!("{} icon", Profile.Name),

				28,
			),

			Profile_Link("", &Profile.Name),

			Code_Or_Dash(&Profile.Preset),

			Code_Or_Dash(&Profile.Variant),

			Join_Flavor_Plain(&Profile.DefaultFlavor),

			Icon_Label(Catalog, &Profile.IconKey),

			Code_Or_Dash(&Profile.CargoProfile),
		]);
	}

	let Profiles_Table = Block(Table(
		&[
			"",

			"Profile",

			"Preset",

			"Shell variant",

			"Shell default flavor",

			"Icon",

			"Cargo",
		],

		Profile_Rows,
	));

	Values.insert(String::from("ProfilesTable"), Profiles_Table.clone());

	Values.insert(
		String::from("FlavorsProse"),

		format!(
			"All **{}** flavor entries. Each overlay page records the values it contributes, the resolved tier table, the shells that default to it, and the profiles whose default shell uses it.",

			Catalog.Flavors.len()
		),
	);

	Values.insert(
		String::from("FlavorsLink"),

		String::from("- [Flavor index](Flavors/README.md)"),
	);

	let mut Flavor_Rows:Vec<Vec<String>> = Vec::new();

	for Flavor in &Catalog.Flavors {
		Flavor_Rows.push(vec![
			Icon_Image(
				Catalog,

				&Flavor.IconKey,

				"Assets/Icons",

				&format!("{} icon", Flavor.Name),

				28,
			),

			Flavor_Link("", &Flavor.Name),

			Flavor
				.Overlay
				.as_deref()
				.map(Code)
				.unwrap_or_else(|| String::from("—")),

			Flavor.Summary.clone(),

			Flavor.DefaultForShells.len().to_string(),

			Flavor.Profiles.len().to_string(),
		]);
	}

	let Flavors_Table = Block(Table(
		&[
			"",

			"Flavor",

			"Overlay",

			"Role",

			"Default shells",

			"Default profiles",
		],

		Flavor_Rows,
	));

	Values.insert(String::from("FlavorsTable"), Flavors_Table.clone());

	Values.insert(
		String::from("ShellsProse"),

		format!(
			"All **{}** shell variants. A shell page records the default flavor list, the workbench entry, the default route and the profiles that use that shell.",

			Catalog.Shells.len()
		),
	);

	Values.insert(
		String::from("ShellsLink"),

		String::from("- [Shell index](Shells/README.md)"),
	);

	let mut Shell_Rows:Vec<Vec<String>> = Vec::new();

	for Shell in &Catalog.Shells {
		Shell_Rows.push(vec![
			Icon_Image(
				Catalog,

				&Shell.IconKey,

				"Assets/Icons",

				&format!("{} icon", Shell.Name),

				28,
			),

			Shell_Link("", &Shell.Name),

			Join_Flavor_Plain(&Shell.DefaultFlavor),

			Code_Or_Dash(&Shell.WorkbenchEntry),

			format!(
				"`{}` / `{}`",

				Shell.Pack,

				if Shell.Boot { "true" } else { "false" }
			),

			Shell.Profiles.len().to_string(),
		]);
	}

	let Shells_Table = Block(Table(
		&[
			"",

			"Shell",

			"Default flavor",

			"Workbench entry",

			"Pack / Boot",

			"Profiles",
		],

		Shell_Rows,
	));

	Values.insert(String::from("ShellsTable"), Shells_Table.clone());

	Values.insert(
		String::from("PresetsProse"),

		format!(
			"All **{}** route presets. A profile selects exactly one preset; the preset fixes the shell, workbench, extension host, transport and compile dimensions.",

			Catalog.Presets.len()
		),
	);

	Values.insert(
		String::from("PresetsLink"),

		String::from("- [Route preset reference](Presets.md)"),
	);

	let mut Preset_Rows:Vec<Vec<String>> = Vec::new();

	for Preset in &Catalog.Presets {
		Preset_Rows.push(vec![
			Code(&Preset.Name),

			Code(&Preset.Dimensions.Shell),

			Code(&Preset.Dimensions.Workbench),

			Code(&Preset.Dimensions.ExtensionHost),

			Code(&Preset.Dimensions.Transport),

			Code(&Preset.Dimensions.Compile),

			Join_Profile_Links("", &Preset.Profiles),
		]);
	}

	let Presets_Table = Block(Table(
		&[
			"Preset",

			"Shell",

			"Workbench",

			"Extension host",

			"Transport",

			"Compile",

			"Profiles",
		],

		Preset_Rows,
	));

	Values.insert(String::from("PresetsTable"), Presets_Table.clone());

	Values.insert(
		String::from("PackagedBuildsProse"),

		String::from(
			"Portable packages built from these profiles follow the layout used by the `.notes/built` index:",
		),
	);

	Values.insert(
		String::from("PackagedLayout"),

		Block(Code_Block(&[
			"built/",

			"  <host>/",

			"    <Variant>/",

			"      <Flavor>/",

			"        <Profile>/",

			"          app/                 # runnable root",

			"          BUILD.json           # command, identity, map, counts, hashes",

			"          SHA256SUMS.txt",
		])),
	);

	Values.insert(
		String::from("PackagedLaunch"),

		String::from(
			"Tauri packages launch `app/Mountain.exe` (or `app/Mountain`). Rest packages launch `app/node.exe app/serve.js --start-server --host 127.0.0.1 --port <port> --without-connection-token --accept-server-license-terms --server-data-dir <dir>`. `BUILD.json` records the variant, flavor, profile, command, counts and hashes; `SHA256SUMS.txt` covers `BUILD.json` and every file under `app/`. The folder is portable code, not portable user data.",
		),
	);

	Values.insert(String::from("Related"), Block(Related_Docs("")));

	Values.insert(
		String::from("Tables"),

		[
			Dimensions,

			Icon_Legend,

			Profiles_Table,

			Flavors_Table,

			Shells_Table,

			Presets_Table,
		]
		.join("\n\n"),
	);

	Render_Template(Catalog, "Index", Values)
}

/// Render the profile index.
pub fn Profiles(Catalog:&Catalog) -> Result<String, String> {

	let Title = "Build profiles";

	let Icon =
		Icon_Image(Catalog, "default", "../Assets/Icons", "Build profiles", 96);

	let mut Values = Common(Title, &Icon, "../");

	Values.insert(
		String::from("Lead"),

		format!(
			"Every reachable route profile (**{}**). Select one with `Maintain Build --Profile <name>`, or inspect it with `Maintain Build ShowProfile <name>`.",

			Catalog.Profiles.len()
		),
	);

	Values.insert(
		String::from("Note"),

		String::from(
			"A profile-only build uses the resolved profile environment. The shell's default flavor list is applied when you build through `--Variant` without `--Flavor`.",
		),
	);

	Values.insert(
		String::from("Summary"),

		format!("All {} reachable route profiles.", Catalog.Profiles.len()),
	);

	let mut Rows:Vec<Vec<String>> = Vec::new();

	for Profile in &Catalog.Profiles {
		Rows.push(vec![
			Icon_Image(
				Catalog,

				&Profile.IconKey,

				"../Assets/Icons",

				&format!("{} icon", Profile.Name),

				28,
			),

			Profile_Link("../", &Profile.Name),

			Code_Or_Dash(&Profile.Preset),

			Code_Or_Dash(&Profile.Variant),

			Join_Flavor_Plain(&Profile.DefaultFlavor),

			Icon_Label(Catalog, &Profile.IconKey),

			Code_Or_Dash(&Profile.CargoProfile),
		]);
	}

	let Profiles_Table = Block(Table(
		&[
			"",

			"Profile",

			"Preset",

			"Shell variant",

			"Shell default flavor",

			"Icon",

			"Cargo",
		],

		Rows,
	));

	Values.insert(String::from("ProfilesTable"), Profiles_Table.clone());

	Values.insert(String::from("Tables"), Profiles_Table);

	Values.insert(String::from("Related"), Block(Related_Docs("../")));

	Render_Template(Catalog, "Profiles", Values)
}

/// Render one profile page.
pub fn Profile(Catalog:&Catalog, Profile:&Profile) -> Result<String, String> {

	let Title = format!("`{}` build profile", Profile.Name);

	let Icon = Icon_Image(
		Catalog,

		&Profile.IconKey,

		"../Assets/Icons",

		&format!("{} icon", Profile.Name),

		128,
	);

	let mut Values = Common(&Title, &Icon, "../");

	let Lead = format!(
		"**Profile:** `{}` · **Preset:** {} · **Shell variant:** {} · **Shell default flavor:** {} · **Icon:** {}",

		Profile.Name,

		Preset_Link("../", &Profile.Preset),

		Shell_Link("../", &Profile.Variant),

		Join_Flavor_Links("../", &Profile.DefaultFlavor),

		Icon_Label(Catalog, &Profile.IconKey)
	);

	Values.insert(String::from("Lead"), Lead);

	Values.insert(
		String::from("Summary"),

		format!(
			"`{}` is the **{}** route profile with shell variant `{}`, shell default flavor {}, and icon **{}**.",

			Profile.Name,

			Profile.Preset,

			Profile.Variant,

			Join_Flavor_Plain(&Profile.DefaultFlavor),

			Icon_Label(Catalog, &Profile.IconKey)
		),
	);

	for (Key, Value) in [
		("Profile", Profile.Name.clone()),

		("ProfileCode", Code(&Profile.Name)),

		("Preset", Profile.Preset.clone()),

		("PresetCode", Code(&Profile.Preset)),

		("PresetLink", Preset_Link("../", &Profile.Preset)),

		("Variant", Profile.Variant.clone()),

		("VariantCode", Code(&Profile.Variant)),

		("ShellLink", Shell_Link("../", &Profile.Variant)),

		("IconKey", Profile.IconKey.clone()),

		("IconLabel", Icon_Label(Catalog, &Profile.IconKey)),

		("DefaultFlavor", Join_Flavor_Plain(&Profile.DefaultFlavor)),

		(
			"DefaultFlavorLinks",

			Join_Flavor_Links("../", &Profile.DefaultFlavor),
		),

		("CargoProfile", Profile.CargoProfile.clone()),

		("CargoProfileCode", Code_Or_Dash(&Profile.CargoProfile)),

		("CargoFeatures", Join_Features(&Profile.Features)),

		("LandRoute", Profile.LandRoute.clone()),

		("LandRouteCode", Code_Or_Dash(&Profile.LandRoute)),

		("Product", Profile.Rest.clone()),

		("ProductCode", Code_Or_Dash(&Profile.Rest)),

		("Pack", Profile.Pack.clone()),

		("PackCode", Code_Or_Dash(&Profile.Pack)),

		(
			"Boot",

			if Profile.Boot {
				String::from("true")
			} else {
				String::from("false")
			},
		),

		("BootCode", Code(if Profile.Boot { "true" } else { "false" })),
	] {
		Values.insert(Key.to_string(), Value);
	}

	let At_A_Glance = Block(Table(
		&["Property", "Value"],

		vec![
			vec![String::from("Profile"), Code(&Profile.Name)],

			vec![
				String::from("Route preset"),

				Preset_Link("../", &Profile.Preset),
			],

			vec![String::from("LandRoute"), Code_Or_Dash(&Profile.LandRoute)],

			vec![
				String::from("Shell variant"),

				Shell_Link("../", &Profile.Variant),
			],

			vec![
				String::from("Shell default flavor (via --Variant)"),

				Join_Flavor_Links("../", &Profile.DefaultFlavor),
			],

			vec![
				String::from("Icon variant"),

				format!(
					"{} (`{}`)",

					Icon_Label(Catalog, &Profile.IconKey),

					Profile.IconKey
				),
			],

			vec![
				String::from("Cargo profile"),

				Code_Or_Dash(&Profile.CargoProfile),
			],

			vec![
				String::from("Cargo features"),

				Join_Features(&Profile.Features),
			],

			vec![String::from("Pack"), Code_Or_Dash(&Profile.Pack)],

			vec![
				String::from("Boot"),

				Code(if Profile.Boot { "true" } else { "false" }),
			],

			vec![String::from("Rest product"), Code_Or_Dash(&Profile.Rest)],
		],
	));

	let Dimensions = Block(Dimensions_Table(&Profile.Dimensions));

	let Routing_Tiers = Block(Environment_Table(
		&Profile.Environment,

		&Tier_Keys(&Profile.Environment),
	));

	let Build_Switches = Block(Environment_Table(
		&Profile.Environment,

		&Build_Switch_Keys(&Profile.Environment),
	));

	Values.insert(String::from("AtAGlanceTable"), At_A_Glance.clone());

	Values.insert(String::from("DimensionsTable"), Dimensions.clone());

	Values.insert(String::from("RoutingTiersTable"), Routing_Tiers.clone());

	Values.insert(String::from("BuildSwitchesTable"), Build_Switches.clone());

	Values.insert(
		String::from("Tables"),

		[At_A_Glance, Dimensions, Routing_Tiers, Build_Switches].join("\n\n"),
	);

	Values.insert(
		String::from("OperatingConditions"),

		Describe_Profile(Catalog, Profile).join("\n\n"),
	);

	Values.insert(
		String::from("BuildCommands"),

		Block(Code_Block_Owned(vec![
			String::from("# Full route-profile build"),

			format!("Maintain Build --Profile {}", Profile.Name),

			String::new(),

			String::from("# Inspect the resolved route without building"),

			format!("Maintain Build ShowProfile {}", Profile.Name),

			String::new(),

			String::from(
				"# Cargo-only build alias (Rust target only; no Tauri packaging)",
			),

			format!("cargo land-{}", Profile.Name),

			String::new(),

			String::from("# Cargo-only check alias"),

			format!("cargo land-check-{}", Profile.Name),
		])),
	);

	Values.insert(String::from("Launch"), Launch_Profile(Profile).join("\n\n"));

	let mut Related:Vec<String> = vec![
		String::from("- [Build manual index](../README.md)"),

		String::from("- [All build profiles](README.md)"),

		String::from("- [Route presets](../Presets.md)"),

		format!(
			"- [Shell: {}](../Shells/{}.md)",

			Profile.Variant,

			Paths::Shell_Slug(&Profile.Variant)
		),
	];

	for Flavor in &Profile.DefaultFlavor {
		Related
			.push(format!("- [Flavor: {}](../Flavors/{}.md)", Flavor, Flavor));
	}

	if Profile.DefaultFlavor.is_empty() {
		Related
			.push(String::from("- [Flavor: Default](../Flavors/Default.md)"));
	}

	Related.push(String::new());

	Related.extend(Related_Docs("../"));

	Values.insert(String::from("Related"), Block(Related));

	Render_Template(Catalog, &format!("Profiles/{}", Profile.Name), Values)
}

/// Render the flavor index.
pub fn Flavors(Catalog:&Catalog) -> Result<String, String> {

	let Title = "Flavors";

	let Icon = Icon_Image(Catalog, "default", "../Assets/Icons", "Flavors", 96);

	let mut Values = Common(Title, &Icon, "../");

	Values.insert(
		String::from("Lead"),

		format!(
			"Every flavor entry (**{}**). The four overlays are selected with `--Flavor`; `Default` means no overlay is applied.",

			Catalog.Flavors.len()
		),
	);

	Values.insert(
		String::from("Summary"),

		format!("All {} flavor entries.", Catalog.Flavors.len()),
	);

	let mut Rows:Vec<Vec<String>> = Vec::new();

	for Flavor in &Catalog.Flavors {
		Rows.push(vec![
			Icon_Image(
				Catalog,

				&Flavor.IconKey,

				"../Assets/Icons",

				&format!("{} icon", Flavor.Name),

				28,
			),

			Flavor_Link("../", &Flavor.Name),

			Flavor
				.Overlay
				.as_deref()
				.map(Code)
				.unwrap_or_else(|| String::from("—")),

			Flavor.Summary.clone(),

			Flavor.DefaultForShells.len().to_string(),

			Flavor.Profiles.len().to_string(),
		]);
	}

	let Flavors_Table = Block(Table(
		&[
			"",

			"Flavor",

			"Overlay",

			"Role",

			"Default shells",

			"Default profiles",
		],

		Rows,
	));

	Values.insert(String::from("FlavorsTable"), Flavors_Table.clone());

	Values.insert(String::from("Tables"), Flavors_Table);

	Values.insert(String::from("Related"), Block(Related_Docs("../")));

	Render_Template(Catalog, "Flavors", Values)
}

/// Render one flavor page.
pub fn Flavor(Catalog:&Catalog, Flavor:&Flavor) -> Result<String, String> {

	let Title = format!("`{}` flavor", Flavor.Name);

	let Icon = Icon_Image(
		Catalog,

		&Flavor.IconKey,

		"../Assets/Icons",

		&format!("{} icon", Flavor.Name),

		128,
	);

	let mut Values = Common(&Title, &Icon, "../");

	let Overlay = match Flavor.Overlay.as_deref() {
		Some(File) => Code(File),

		None => String::from("none (no overlay)"),
	};

	let Lead = format!(
		"**Overlay:** {} · **Icon:** {} · **Default for shells:** {}",

		Overlay,

		Icon_Label(Catalog, &Flavor.IconKey),

		Join_Shell_Links("../", &Flavor.DefaultForShells)
	);

	Values.insert(String::from("Lead"), Lead);

	Values.insert(String::from("Summary"), Flavor.Summary.clone());

	for (Key, Value) in [
		("Flavor", Flavor.Name.clone()),

		("FlavorCode", Code(&Flavor.Name)),

		("Overlay", Overlay),

		("OverlayFile", Flavor.Overlay.clone().unwrap_or_default()),

		("IconKey", Flavor.IconKey.clone()),

		("IconLabel", Icon_Label(Catalog, &Flavor.IconKey)),

		("DefaultShells", Join_Shell_Links("../", &Flavor.DefaultForShells)),

		("DefaultShellsCount", Flavor.DefaultForShells.len().to_string()),

		("ProfilesCount", Flavor.Profiles.len().to_string()),
	] {
		Values.insert(Key.to_string(), Value);
	}

	let Overlay_Values = if Flavor.OverlayValues.is_empty() {
		String::from(
			"No `.env.Land.*` overlay file is applied. The base environment and the shell's default flavors decide the result.",
		)
	} else {
		let mut Rows:Vec<Vec<String>> = Vec::new();

		for (Key, Value) in &Flavor.OverlayValues {
			Rows.push(vec![Code(Key), Code_Or_Dash(Value)]);
		}

		Block(Table(&["Overlay key", "Value"], Rows))
	};

	let Routing_Tiers = Block(Environment_Table(
		&Flavor.Environment,

		&Tier_Keys(&Flavor.Environment),
	));

	Values.insert(String::from("OverlayValues"), Overlay_Values.clone());

	Values.insert(String::from("RoutingTiersTable"), Routing_Tiers.clone());

	Values.insert(
		String::from("Tables"),

		format!("{Overlay_Values}\n\n{Routing_Tiers}"),
	);

	let (Select_Commands, Select_Note) = if Flavor.Overlay.is_none() {
		(
			Block(Code_Block(&[
				"# No explicit flavor",

				"Maintain Build --Variant Browser",

				"",

				"# Profile-only build: the shell's default flavor list applies",

				"Maintain Build --Profile web-browser",
			])),

			String::from(
				"`Default` is not a flag. Omit `--Flavor`, or choose a shell whose default flavor list is empty. The shell pages list which shells default to no overlay.",
			),
		)
	} else {
		let Name = Flavor.Name.as_str();

		let Commands = Block(Code_Block_Owned(vec![
			format!("Maintain Build --Flavor {Name}"),

			format!("Maintain Build --Variant Mountain --Flavor {Name}"),

			format!("Maintain Build --Variant Electron --Flavor {Name}"),

			String::new(),

			String::from("# Combine a tier flavor with Bundled"),

			String::from(
				"Maintain Build --Variant Bundled/Workbench --Flavor Full+Bundled",
			),
		]));

		let Note = match matches!(Name, "RustOnly" | "NodeFirst" | "Full") {
			true => {
				String::from(
					"`RustOnly`, `NodeFirst` and `Full` are mutually exclusive. `Bundled` is a packaging overlay and can be combined with one of them.",
				)
			},

			false => String::new(),
		};

		(Commands, Note)
	};

	Values.insert(String::from("SelectCommands"), Select_Commands);

	Values.insert(String::from("SelectNote"), Select_Note);

	Values.insert(String::from("OperatingBehavior"), Flavor_Behavior(Flavor));

	let Default_Shell_List = if Flavor.DefaultForShells.is_empty() {
		String::from("No current shell defaults to this flavor.")
	} else {
		Block(
			Flavor
				.DefaultForShells
				.iter()
				.map(|Shell| {
					format!(
						"- [{}](../Shells/{}.md)",

						Shell,

						Paths::Shell_Slug(Shell)
					)
				})
				.collect(),
		)
	};

	Values.insert(String::from("DefaultShellList"), Default_Shell_List);

	let Profiles_Using = if Flavor.Profiles.is_empty() {
		String::from(
			"No current profile's shell default flavor includes this flavor. A profile-only build still uses the resolved profile environment.",
		)
	} else {
		Block(
			Flavor
				.Profiles
				.iter()
				.map(|Profile| {
					format!("- [{}](../Profiles/{}.md)", Profile, Profile)
				})
				.collect(),
		)
	};

	Values.insert(String::from("ProfilesUsingFlavor"), Profiles_Using);

	let mut Related:Vec<String> = vec![
		String::from("- [Build manual index](../README.md)"),

		String::from("- [All flavors](README.md)"),

		String::from("- [All build profiles](../Profiles/README.md)"),

		String::from("- [All shell variants](../Shells/README.md)"),

		String::new(),
	];

	Related.extend(Related_Docs("../"));

	Values.insert(String::from("Related"), Block(Related));

	Render_Template(Catalog, &format!("Flavors/{}", Flavor.Name), Values)
}

/// Render the shell index.
pub fn Shells(Catalog:&Catalog) -> Result<String, String> {

	let Title = "Shell variants";

	let Icon =
		Icon_Image(Catalog, "default", "../Assets/Icons", "Shell variants", 96);

	let mut Values = Common(Title, &Icon, "../");

	Values.insert(
		String::from("Lead"),

		format!(
			"Every shell variant (**{}**). A shell selects the workbench entry and the default flavor list; a profile's Route record may still override the effective `Variant`, `Pack` and `Boot`.",

			Catalog.Shells.len()
		),
	);

	Values.insert(
		String::from("Summary"),

		format!("All {} shell variants.", Catalog.Shells.len()),
	);

	let mut Rows:Vec<Vec<String>> = Vec::new();

	for Shell in &Catalog.Shells {
		Rows.push(vec![
			Icon_Image(
				Catalog,

				&Shell.IconKey,

				"../Assets/Icons",

				&format!("{} icon", Shell.Name),

				28,
			),

			Shell_Link("../", &Shell.Name),

			Join_Flavor_Plain(&Shell.DefaultFlavor),

			Code_Or_Dash(&Shell.WorkbenchEntry),

			format!(
				"`{}` / `{}`",

				Shell.Pack,

				if Shell.Boot { "true" } else { "false" }
			),

			Shell.Profiles.len().to_string(),
		]);
	}

	let Shells_Table = Block(Table(
		&[
			"",

			"Shell",

			"Default flavor",

			"Workbench entry",

			"Pack / Boot",

			"Profiles",
		],

		Rows,
	));

	Values.insert(String::from("ShellsTable"), Shells_Table.clone());

	Values.insert(String::from("Tables"), Shells_Table);

	Values.insert(String::from("Related"), Block(Related_Docs("../")));

	Render_Template(Catalog, "Shells", Values)
}

/// Render one shell page.
pub fn Shell(Catalog:&Catalog, Shell:&Shell) -> Result<String, String> {

	let Title = format!("`{}` shell", Shell.Name);

	let Icon = Icon_Image(
		Catalog,

		&Shell.IconKey,

		"../Assets/Icons",

		&format!("{} icon", Shell.Name),

		128,
	);

	let mut Values = Common(&Title, &Icon, "../");

	let Lead = format!(
		"**Default flavor:** {} · **Icon:** {} · **Shell page:** {} · **Workbench entry:** {}",

		Join_Flavor_Links("../", &Shell.DefaultFlavor),

		Icon_Label(Catalog, &Shell.IconKey),

		Code_Or_Dash(&Shell.ShellPage),

		Code_Or_Dash(&Shell.WorkbenchEntry)
	);

	Values.insert(String::from("Lead"), Lead);

	Values.insert(String::from("Summary"), Shell.Summary.clone());

	for (Key, Value) in [
		("Shell", Shell.Name.clone()),

		("ShellCode", Code(&Shell.Name)),

		("Slug", Shell.Slug.clone()),

		("SlugCode", Code(&Shell.Slug)),

		("IconKey", Shell.IconKey.clone()),

		("IconLabel", Icon_Label(Catalog, &Shell.IconKey)),

		("DefaultFlavor", Join_Flavor_Plain(&Shell.DefaultFlavor)),

		("DefaultFlavorLinks", Join_Flavor_Links("../", &Shell.DefaultFlavor)),

		("ShellPage", Shell.ShellPage.clone()),

		("ShellPageCode", Code_Or_Dash(&Shell.ShellPage)),

		("WorkbenchEntry", Shell.WorkbenchEntry.clone()),

		("WorkbenchEntryCode", Code_Or_Dash(&Shell.WorkbenchEntry)),

		("Pack", Shell.Pack.clone()),

		("PackCode", Code_Or_Dash(&Shell.Pack)),

		(
			"Boot",

			if Shell.Boot {
				String::from("true")
			} else {
				String::from("false")
			},
		),

		("BootCode", Code(if Shell.Boot { "true" } else { "false" })),

		("LandRoute", Shell.LandRoute.clone()),

		("LandRouteCode", Code_Or_Dash(&Shell.LandRoute)),

		("ProfilesCount", Shell.Profiles.len().to_string()),
	] {
		Values.insert(Key.to_string(), Value);
	}

	let At_A_Glance = Block(Table(
		&["Property", "Value"],

		vec![
			vec![String::from("Shell"), Code(&Shell.Name)],

			vec![String::from("Slug"), Code(&Shell.Slug)],

			vec![
				String::from("Default flavor"),

				Join_Flavor_Links("../", &Shell.DefaultFlavor),
			],

			vec![
				String::from("Icon variant"),

				format!(
					"{} (`{}`)",

					Icon_Label(Catalog, &Shell.IconKey),

					Shell.IconKey
				),
			],

			vec![String::from("Shell page"), Code_Or_Dash(&Shell.ShellPage)],

			vec![
				String::from("Workbench entry"),

				Code_Or_Dash(&Shell.WorkbenchEntry),
			],

			vec![String::from("Pack"), Code_Or_Dash(&Shell.Pack)],

			vec![
				String::from("Boot"),

				Code(if Shell.Boot { "true" } else { "false" }),
			],

			vec![String::from("LandRoute"), Code_Or_Dash(&Shell.LandRoute)],
		],
	));

	let Routing_Tiers = Block(Environment_Table(
		&Shell.Environment,

		&Tier_Keys(&Shell.Environment),
	));

	Values.insert(String::from("AtAGlanceTable"), At_A_Glance.clone());

	Values.insert(String::from("RoutingTiersTable"), Routing_Tiers.clone());

	Values.insert(
		String::from("Tables"),

		format!("{At_A_Glance}\n\n{Routing_Tiers}"),
	);

	Values.insert(
		String::from("OperatingBehavior"),

		Describe_Shell(Shell).join("\n\n"),
	);

	Values.insert(
		String::from("BuildCommands"),

		Block(Code_Block_Owned(vec![
			format!("Maintain Build --Variant {}", Shell.Name),

			format!(
				"Maintain Build --Variant {} --Flavor RustOnly",

				Shell.Name
			),

			format!(
				"Maintain Build --Variant {} --Flavor NodeFirst",

				Shell.Name
			),

			format!("Maintain Build --Variant {} --Flavor Full", Shell.Name),

			format!(
				"Maintain Build --Variant {} --Flavor Full+Bundled",

				Shell.Name
			),

			String::from("Maintain Build --Profile debug-mountain"),
		])),
	);

	let Profiles_Using = if Shell.Profiles.is_empty() {
		String::from(
			"No current route profile selects this shell variant directly; use `--Variant` to select it explicitly.",
		)
	} else {
		Block(
			Shell
				.Profiles
				.iter()
				.map(|Profile| {
					format!("- [{}](../Profiles/{}.md)", Profile, Profile)
				})
				.collect(),
		)
	};

	Values.insert(String::from("ProfilesUsingShell"), Profiles_Using);

	let mut Related:Vec<String> = vec![
		String::from("- [Build manual index](../README.md)"),

		String::from("- [All shell variants](README.md)"),

		String::from("- [All build profiles](../Profiles/README.md)"),

		String::from("- [All flavors](../Flavors/README.md)"),

		String::new(),
	];

	Related.extend(Related_Docs("../"));

	Values.insert(String::from("Related"), Block(Related));

	Render_Template(Catalog, &format!("Shells/{}", Shell.Slug), Values)
}

/// Render the route-preset reference.
pub fn Presets(Catalog:&Catalog) -> Result<String, String> {

	let Title = "Route presets";

	let mut Values = Common(Title, "", "");

	Values.insert(
		String::from("Lead"),

		format!(
			"All **{}** route presets. A profile selects one preset; the preset fixes the five route dimensions. The profiles column lists every profile that selects the preset.",

			Catalog.Presets.len()
		),
	);

	Values.insert(
		String::from("Summary"),

		format!("All {} route presets.", Catalog.Presets.len()),
	);

	let mut Rows:Vec<Vec<String>> = Vec::new();

	for Preset in &Catalog.Presets {
		Rows.push(vec![
			Code(&Preset.Name),

			Code(&Preset.Dimensions.Shell),

			Code(&Preset.Dimensions.Workbench),

			Code(&Preset.Dimensions.ExtensionHost),

			Code(&Preset.Dimensions.Transport),

			Code(&Preset.Dimensions.Compile),

			Join_Profile_Links("", &Preset.Profiles),
		]);
	}

	let Presets_Table = Block(Table(
		&[
			"Preset",

			"Shell",

			"Workbench",

			"Extension host",

			"Transport",

			"Compile",

			"Profiles",
		],

		Rows,
	));

	Values.insert(String::from("PresetsTable"), Presets_Table.clone());

	Values.insert(String::from("Tables"), Presets_Table);

	let mut Related:Vec<String> = vec![
		String::from("- [Build manual index](README.md)"),

		String::from("- [All build profiles](Profiles/README.md)"),

		String::from("- [All flavors](Flavors/README.md)"),

		String::from("- [All shell variants](Shells/README.md)"),

		String::new(),
	];

	Related.extend(Related_Docs(""));

	Values.insert(String::from("Related"), Block(Related));

	Render_Template(Catalog, "Presets", Values)
}

fn Common(Title:&str, Icon:&str, Nav_Prefix:&str) -> BTreeMap<String, String> {

	let mut Values:BTreeMap<String, String> = BTreeMap::new();

	Values.insert(String::from("Title"), Title.to_string());

	Values.insert(String::from("Icon"), Icon.to_string());

	Values.insert(
		String::from("Notice"),

		String::from(
			"> Generated by `Maintain Manual` from the live route, flavor and icon tables and the authored text sources. Do not edit by hand.",
		),
	);

	Values.insert(String::from("Nav"), Nav(Nav_Prefix));

	Values
}

fn Block(Lines:Vec<String>) -> String {

	Lines.join("\n").trim_end().to_string()
}

fn Render_Template(
	Catalog:&Catalog,

	Key:&str,

	Values:BTreeMap<String, String>,
) -> Result<String, String> {

	let Source = Catalog
		.Templates
		.get(Key)
		.map(String::as_str)
		.unwrap_or_else(|| Text::Defaults::Fn(Key));

	let Text = Text::Resolve::Fn(Source, &Values, Key)?;

	let cx = Cx::new();

	crate::Template::Render::Fn(view! {
		(Unescaped::new_unchecked(Text))
	})
}

fn Nav(Prefix:&str) -> String {

	format!(
		"[Manual index]({Prefix}README.md) · [Profiles]({Prefix}Profiles/README.md) · [Flavors]({Prefix}Flavors/README.md) · [Shells]({Prefix}Shells/README.md) · [Presets]({Prefix}Presets.md)"
	)
}

fn Related_Docs(Prefix:&str) -> Vec<String> {

	let Docs = format!("{Prefix}../");

	vec![
		format!("- [Building]({Docs}GitHub/Building.md)"),

		format!("- [Build matrix]({Docs}GitHub/BuildMatrix.md)"),

		format!("- [Build pipeline]({Docs}GitHub/BuildPipeline.md)"),

		format!(
			"- [Environment variables]({Docs}GitHub/EnvironmentVariables.md)"
		),

		format!("- [Documentation index]({Docs}INDEX.md)"),
	]
}

fn Dimensions_Table(Dimensions:&Dimensions) -> Vec<String> {

	Table(
		&["Dimension", "Value"],

		vec![
			vec![String::from("Shell"), Code(&Dimensions.Shell)],

			vec![String::from("Workbench"), Code(&Dimensions.Workbench)],

			vec![
				String::from("Extension host"),

				Code(&Dimensions.ExtensionHost),
			],

			vec![String::from("Transport"), Code(&Dimensions.Transport)],

			vec![String::from("Compile"), Code(&Dimensions.Compile)],
		],
	)
}

fn Describe_Profile(Catalog:&Catalog, Profile:&Profile) -> Vec<String> {

	let mut Parts:Vec<String> = Vec::new();

	Parts.push(format!(
		"This profile selects the **{}** preset: {}.",

		Profile.Preset,

		Describe_Dimensions(&Profile.Dimensions)
	));

	Parts.push(Shell_Behavior(&Profile.Dimensions.Shell));

	Parts.push(Workbench_Behavior(&Profile.Dimensions.Workbench));

	Parts.push(ExtensionHost_Behavior(&Profile.Dimensions.ExtensionHost));

	Parts.push(Transport_Behavior(&Profile.Dimensions.Transport));

	Parts.push(Compile_Behavior(&Profile.Dimensions.Compile));

	Parts.push(format!(
		"The resolved environment sets `NODE_ENV={}`, `RUST_LOG={}`, `Compile={}`, `Debug={}`, `TierIPC={}`, `TierExtensionHost={}`, `TierWebSocket={}`, and `TierRemoteProcedureCall={}`. `Pack={}` and `Boot={}`.",

		Env_Value(&Profile.Environment, "NODE_ENV"),

		Env_Value(&Profile.Environment, "RUST_LOG"),

		Env_Value(&Profile.Environment, "Compile"),

		Env_Value(&Profile.Environment, "Debug"),

		Env_Value(&Profile.Environment, "TierIPC"),

		Env_Value(&Profile.Environment, "TierExtensionHost"),

		Env_Value(&Profile.Environment, "TierWebSocket"),

		Env_Value(&Profile.Environment, "TierRemoteProcedureCall"),

		Env_Value(&Profile.Environment, "Pack"),

		Env_Value(&Profile.Environment, "Boot")
	));

	if Profile.Boot {
		Parts.push(String::from(
			"`Boot=true` means the shell loads the bundled workbench directly when `Pack` contains the active variant. The icon and the effective boot path come from this Route record, even when the shell has a different default flavor.",
		));
	}

	Parts.push(format!(
		"The shell's default flavor list is {}. It applies when you build through `--Variant` without `--Flavor`; this profile-only build uses the resolved environment in the tables below. The icon is **{}** (`{}`).",

		Join_Flavor_Plain(&Profile.DefaultFlavor),

		Icon_Label(Catalog, &Profile.IconKey),

		Profile.IconKey
	));

	Parts
}

fn Describe_Shell(Shell:&Shell) -> Vec<String> {

	let mut Parts:Vec<String> = Vec::new();

	Parts.push(Shell.Summary.clone());

	let Behavior = match Shell.Name.as_str() {
		"Browser" | "BrowserProxy" => Shell_Behavior("Browser"),

		"Electron" => Shell_Behavior("Electron"),

		"Node" => Shell_Behavior("Node"),

		"Bundled/Browser" | "Bundled/Electron" | "Bundled/Sessions"
		| "Bundled/Workbench" => Shell_Behavior("Tauri"),

		_ => format!("The shell is `{}`.", Shell.Name),
	};

	Parts.push(Behavior);

	Parts.push(format!(
		"The shell page is `{}` and the workbench entry is `{}`.",

		Shell.ShellPage, Shell.WorkbenchEntry
	));

	Parts.push(format!(
		"With no `--Flavor`, this shell selects {}. Its default resolution sets Pack={}, Boot={}, LandRoute={}, TierIPC={}, TierExtensionHost={}, TierWebSocket={}, and TierRemoteProcedureCall={}.",

		Join_Flavor_Plain(&Shell.DefaultFlavor),

		Code_Or_Dash(&Shell.Pack),

		Code(if Shell.Boot { "true" } else { "false" }),

		Code_Or_Dash(&Shell.LandRoute),

		Code_Or_Dash(&Env_Value(&Shell.Environment, "TierIPC")),

		Code_Or_Dash(&Env_Value(&Shell.Environment, "TierExtensionHost")),

		Code_Or_Dash(&Env_Value(&Shell.Environment, "TierWebSocket")),

		Code_Or_Dash(&Env_Value(
			&Shell.Environment,

			"TierRemoteProcedureCall"
		))
	));

	Parts
}

fn Flavor_Behavior(Flavor:&Flavor) -> String {

	match Flavor.Name.as_str() {
		"Default" => {
			String::from(
				"No flavor overlay is applied. The base `.env.Land` tiers and the selected shell's default flavors decide routing. The Default icon is used when no shell or flavor rule selects another variant.",
			)
		},

		"RustOnly" => {
			String::from(
				"Every subsystem tier routes to Mountain. IPC, terminal, SCM, language features, search, storage, tasks, auth, encryption and the other routable services use the Rust-native path, with no Node fallback. `TierExtensionHost=Process` keeps the extension host in its own process; `TierWebSocket=Disabled`.",
			)
		},

		"NodeFirst" => {
			String::from(
				"Every subsystem tier routes to Node/Cocoon. IPC, terminal, SCM, language features, search, storage, tasks, auth, encryption and the other routable services use the Node.js waterfall. `TierExtensionHost=Process` keeps the extension host in its own process; `TierWebSocket=Disabled`.",
			)
		},

		"Full" => {
			String::from(
				"Mountain owns the Rust-native subsystems. `TierIPC=NodeDeferred` sends unknown commands to Cocoon after Mountain misses; Tasks and Auth route to Node; WebSocket uses Mist. This is the hybrid flavor intended to ship once Mist is stable.",
			)
		},

		"Bundled" => {
			String::from(
				"`Bundled` is a packaging overlay, not a tier-routing overlay. It contributes the `Bundled` icon and the pack/boot switches, and `Bundled/*` shell variants add it automatically. Pair it with a tier flavor; the shell defaults use `Full+Bundled`. The overlay file itself carries the pack/boot defaults; the shell or the Route record sets the effective `Pack` and `Boot` values.",
			)
		},

		_ => {
			format!(
				"Overlay `{}` is applied. The overlay table above lists the keys it contributes and the routing table lists the resolved tiers.",

				Flavor.Name
			)
		},
	}
}

fn Describe_Dimensions(Dimensions:&Dimensions) -> String {

	format!(
		"shell `{}`, workbench `{}`, extension host `{}`, transport `{}`, compile `{}`",

		Dimensions.Shell,

		Dimensions.Workbench,

		Dimensions.ExtensionHost,

		Dimensions.Transport,

		Dimensions.Compile
	)
}

fn Shell_Behavior(Shell:&str) -> String {

	match Shell {
		"Tauri" => {
			String::from(
				"The app runs inside the native Tauri shell. Mountain supplies the native backend and the WebView loads the workbench.",
			)
		},

		"Browser" => {
			String::from(
				"The app runs in a browser. There is no Tauri native window; the workbench is served from the Rest/Sky output.",
			)
		},

		"Node" => {
			String::from(
				"The app runs as a Node process. It can serve the workbench over HTTP and/or host the extension host without a desktop window.",
			)
		},

		"Electron" => {
			String::from(
				"The app runs inside an Electron shell. The desktop workbench is loaded by Electron rather than Tauri.",
			)
		},

		_ => format!("The shell is `{Shell}`."),
	}
}

fn Workbench_Behavior(Workbench:&str) -> String {

	match Workbench {
		"Bundled" => {
			String::from(
				"The workbench is a pre-bundled Vite/Astro asset tree; when `Boot=true` the shell loads that bundle directly.",
			)
		},

		"Embedded" => {
			String::from(
				"The workbench is embedded in the native app and served through Tauri's asset protocol.",
			)
		},

		"Static" => {
			String::from(
				"The workbench is static assets. The shell loads them directly or through the local server, depending on the route.",
			)
		},

		"None" => {
			String::from(
				"No workbench is started. This route is for headless/server or worker operation.",
			)
		},

		"Server" => String::from("The workbench is served by the Node server."),

		"RemoteWeb" => {
			String::from(
				"The workbench is a remote web client served by the server.",
			)
		},

		"Sky" => String::from("The Sky workbench route is used."),

		"Desktop" => String::from("The desktop workbench is used."),

		_ => format!("The workbench mode is `{Workbench}`."),
	}
}

fn ExtensionHost_Behavior(ExtensionHost:&str) -> String {

	match ExtensionHost {
		"CocoonNode" => {
			String::from("Extensions run in the Node.js Cocoon extension host.")
		},

		"CocoonInProcess" => {
			String::from("Extensions run in the in-process Cocoon host.")
		},

		"ServerNode" => {
			String::from("Extensions run in the server-side Node host.")
		},

		"WebWorker" => String::from("Extensions run in a Web Worker host."),

		"GroveWASM" => String::from("Extensions run in the Grove WASM host."),

		"None" => String::from("No extension host is started."),

		_ => format!("The extension host is `{ExtensionHost}`."),
	}
}

fn Transport_Behavior(Transport:&str) -> String {

	match Transport {
		"TauriIPC" => {
			String::from("Renderer-to-backend traffic uses Tauri IPC.")
		},

		"TauriChannel" => {
			String::from("Renderer-to-backend traffic uses Tauri channels.")
		},

		"ElectronIPC" => {
			String::from("Renderer-to-backend traffic uses Electron IPC.")
		},

		"VineGRPC" => {
			String::from("Renderer-to-backend traffic uses Vine gRPC.")
		},

		"VineGRPCWeb" => {
			String::from("Renderer-to-backend traffic uses Vine gRPC-Web.")
		},

		"WebSocketDirect" => {
			String::from("Renderer-to-backend traffic uses a direct WebSocket.")
		},

		"ServerWS" => {
			String::from(
				"Renderer-to-backend traffic uses the server WebSocket.",
			)
		},

		_ => format!("The transport is `{Transport}`."),
	}
}

fn Compile_Behavior(Compile:&str) -> String {

	match Compile {
		"Static,ExtensionHost" => {
			String::from(
				"The build compiles static workbench assets and the extension host.",
			)
		},

		"Static,ExtensionHostWorker" => {
			String::from(
				"The build compiles static assets and a worker-based extension host.",
			)
		},

		"Static" => String::from("The build compiles static workbench assets."),

		"ExtensionHost" => {
			String::from("The build compiles the extension host only.")
		},

		"Desktop" => String::from("The build compiles the desktop workbench."),

		"IPC" => String::from("The build compiles the IPC workbench path."),

		"Server" => {
			String::from("The build compiles the server workbench path.")
		},

		_ => format!("The build compiles `{Compile}`."),
	}
}

fn Launch_Profile(Profile:&Profile) -> Vec<String> {

	let Level = match Profile.CargoProfile.as_str() {
		"release" => "release",

		_ => "debug",
	};

	let mut Parts:Vec<String> = Vec::new();

	match Profile.Dimensions.Shell.as_str() {
		"Tauri" => {
			Parts.push(format!(
				"The native binary is `Element/Mountain/Target/{Level}/Mountain` (`.exe` on Windows). The Tauri bundle is under `Element/Mountain/Target/{Level}/bundle/`. Run from the app directory; resource resolution is relative to the executable.",
			));

			Parts.push(format!(
				"The shell is `{}` and the workbench entry is `{}`. The resolved Pack={} and Boot={} decide whether the bundled workbench is loaded directly.",

				Profile.Variant,

				Profile.Dimensions.Workbench,

				Code_Or_Dash(&Profile.Pack),

				Code(if Profile.Boot { "true" } else { "false" })
			));
		},

		"Node" | "Browser" => {
			Parts.push(format!(
				"The build leaves the Rest tree at `Element/Rest/Target/Microsoft/VSCode/`. The shell is `{}` with workbench `{}`.",

				Profile.Variant, Profile.Dimensions.Workbench
			));

			if Profile.Rest == "Server" {
				Parts.push(String::from(
					"Start the server with Node: `node serve.js --start-server --host 127.0.0.1 --port <port> --without-connection-token --accept-server-license-terms --server-data-dir <dir>`. The same arguments are used by Mountain's server management.",
				));
			} else {
				Parts.push(String::from(
					"This route's Rest product is not `Server`, so `serve.js` is not guaranteed. Use the shell/workbench entry named by the preset and the generated static tree; headless and worker routes may have no HTTP entrypoint.",
				));
			}
		},

		"Electron" => {
			Parts.push(format!(
				"The app runs through the Electron shell. The workbench entry is `{}`; build the desktop workbench and launch it through Electron rather than the Tauri binary.",

				Profile.Dimensions.Workbench
			));
		},

		_ => {
			Parts.push(format!(
				"Launch through the `{}` shell. The workbench entry is `{}`.",

				Profile.Dimensions.Shell, Profile.Dimensions.Workbench
			));
		},
	}

	Parts
}

fn Environment_Table(
	Environment:&BTreeMap<String, String>,

	Keys:&[String],
) -> Vec<String> {

	if Keys.is_empty() {
		return vec![
			String::from("No matching keys in the resolved environment."),

			String::new(),
		];
	}

	let mut Rows:Vec<Vec<String>> = Vec::new();

	for Key in Keys {
		Rows.push(vec![
			Code(Key),

			Code_Or_Dash(
				Environment.get(Key).map(String::as_str).unwrap_or(""),
			),
		]);
	}

	Table(&["Key", "Value"], Rows)
}

fn Tier_Keys(Environment:&BTreeMap<String, String>) -> Vec<String> {

	Environment.keys().filter(|Key| Key.starts_with("Tier")).cloned().collect()
}

fn Build_Switch_Keys(Environment:&BTreeMap<String, String>) -> Vec<String> {

	const Order:&[&str] = &[
		"LandRoute",

		"LandPreset",

		"Variant",

		"Product",

		"Pack",

		"Boot",

		"IconVariant",

		"NODE_ENV",

		"NODE_VERSION",

		"NODE_OPTIONS",

		"Bundle",

		"Clean",

		"Compile",

		"Debug",

		"RUST_LOG",

		"ProductFlavor",

		"LandBundleMode",

		"LandBundleVariant",

		"Browser",

		"BrowserProxy",

		"Electron",

		"Mountain",

		"Wind",

		"Compiler",
	];

	Order
		.iter()
		.filter(|Key| Environment.contains_key(**Key))
		.map(|Key| (*Key).to_string())
		.collect()
}

fn Join_Features(Features:&[String]) -> String {

	match Features.is_empty() {
		true => String::from("none"),

		false => format!("`{}`", Features.join(", ")),
	}
}

fn Link(Label:&str, Target:&str) -> String {

	format!("[{}]({})", Escape_Cell(Label), Target)
}

fn Join_Flavor_Plain(Values:&[String]) -> String {

	match Values.is_empty() {
		true => String::from("Default (no overlay)"),

		false => {
			Values
				.iter()
				.map(|Each| format!("`{Each}`"))
				.collect::<Vec<_>>()
				.join(" + ")
		},
	}
}

fn Join_Flavor_Links(Prefix:&str, Values:&[String]) -> String {

	match Values.is_empty() {
		true => Flavor_Link(Prefix, "Default"),

		false => {
			Values
				.iter()
				.map(|Each| Flavor_Link(Prefix, Each))
				.collect::<Vec<_>>()
				.join(" + ")
		},
	}
}

fn Join_Shell_Links(Prefix:&str, Values:&[String]) -> String {

	match Values.is_empty() {
		true => String::from("none"),

		false => {
			Values
				.iter()
				.map(|Each| Shell_Link(Prefix, Each))
				.collect::<Vec<_>>()
				.join(", ")
		},
	}
}

fn Join_Profile_Links(Prefix:&str, Values:&[String]) -> String {

	match Values.is_empty() {
		true => String::from("—"),

		false => {
			Values
				.iter()
				.map(|Each| Profile_Link(Prefix, Each))
				.collect::<Vec<_>>()
				.join(", ")
		},
	}
}

fn Profile_Link(Prefix:&str, Name:&str) -> String {

	format!("[{}]({Prefix}Profiles/{}.md)", Escape_Cell(Name), Name)
}

fn Flavor_Link(Prefix:&str, Name:&str) -> String {

	format!("[{}]({Prefix}Flavors/{}.md)", Escape_Cell(Name), Name)
}

fn Shell_Link(Prefix:&str, Name:&str) -> String {

	format!(
		"[{}]({Prefix}Shells/{}.md)",

		Escape_Cell(Name),

		Paths::Shell_Slug(Name)
	)
}

fn Preset_Link(Prefix:&str, Name:&str) -> String {

	format!("[`{}`]({Prefix}Presets.md)", Escape_Cell(Name))
}

fn Icon_Label(Catalog:&Catalog, Key:&str) -> String {

	Catalog
		.Icons
		.iter()
		.find(|Each| Each.Key == Key)
		.map(|Each| Each.Label.clone())
		.unwrap_or_else(|| Key.to_string())
}

fn Icon_Image(
	Catalog:&Catalog,

	Key:&str,

	Prefix:&str,

	Alt:&str,

	Size:u32,
) -> String {

	let Alt = match Alt.is_empty() {
		true => Icon_Label(Catalog, Key),

		false => Alt.to_string(),
	};

	format!(
		"<img src=\"{}/{}/icon.png\" width=\"{}\" height=\"{}\" alt=\"{}\" />",

		Prefix.trim_end_matches('/'),

		Key,

		Size,

		Size,

		Escape_Attr(&Alt)
	)
}

fn Table(Header:&[&str], Rows:Vec<Vec<String>>) -> Vec<String> {

	let mut Out:Vec<String> = Vec::new();

	Out.push(format!("| {} |", Header.join(" | ")));

	Out.push(format!("| {} |", vec!["---"; Header.len()].join(" | ")));

	for Row in Rows {
		Out.push(format!("| {} |", Row.join(" | ")));
	}

	Out.push(String::new());

	Out
}

fn Code_Block(Lines:&[&str]) -> Vec<String> {

	let mut Out:Vec<String> = vec![String::from("```sh")];

	Out.extend(Lines.iter().map(|Each| (*Each).to_string()));

	Out.push(String::from("```"));

	Out.push(String::new());

	Out
}

fn Code_Block_Owned(Lines:Vec<String>) -> Vec<String> {

	let mut Out:Vec<String> = vec![String::from("```sh")];

	Out.extend(Lines);

	Out.push(String::from("```"));

	Out.push(String::new());

	Out
}

fn Code(Value:&str) -> String { format!("`{}`", Escape_Cell(Value)) }

fn Code_Or_Dash(Value:&str) -> String {

	match Value.is_empty() {
		true => String::from("—"),

		false => Code(Value),
	}
}

fn Env_Value(Environment:&BTreeMap<String, String>, Key:&str) -> String {

	match Environment.get(Key) {
		Some(Value) if !Value.is_empty() => Value.clone(),

		_ => String::from("unset"),
	}
}

fn Escape_Cell(Value:&str) -> String {

	Value.replace('|', "\\|").replace('\r', " ").replace('\n', " ")
}

fn Escape_Attr(Value:&str) -> String {

	Value
		.replace('&', "&amp;")
		.replace('"', "&quot;")
		.replace('<', "&lt;")
		.replace('>', "&gt;")
}
