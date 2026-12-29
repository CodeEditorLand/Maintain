//! # WorkspaceTopology::Owner: the authored workspace topology
//!
//! ## Contract
//!
//! - `Packages`: the npm workspace packages (`Root`, `Common`, `Wind`, `Sky`,
//!   `Cocoon`, `Rest`, `Worker`, `Echo`) with their directory and manifest.
//! - `Exports`: the one authored internal export map of each package that
//!   exposes one (`Common`, `Wind`). External dependency versions never live
//!   here: the owner projects only the internal sections and leaves every
//!   external entry of the checked-in manifests untouched.
//! - `Dependencies`: the authored internal package edges (`dependencies` /
//!   `devDependencies`) projected as the workspace version of the target
//!   package. `External_Pins`: published `@codeeditorland/*` pins that are
//!   deliberately not workspace links and stay verbatim (`Echo` pins published
//!   `@codeeditorland/common@0.0.6`; `Rest` optional platform binaries).
//! - `Tsconfigs` and `Base_Tsconfigs`: the complete projected
//!   `compilerOptions.paths` of each TypeScript consumer, including the
//!   package-specific `vscode` and upstream `.d.ts` shims; `Source_Aliases`:
//!   the authored alias blocks of the vitest and Astro configuration files.
//! - `Standalone_Crates`: member crates that are not shared through
//!   `[workspace.dependencies]` (`Addon`, the two `Example*` binaries and
//!   `Extension`, which `Harness` reaches by direct path; and `Connective`,
//!   `Exchange`, `Grove`, `Mountain` and `SideCar`, which no member manifest
//!   depends on). Every other discovered member gets an internal workspace
//!   dependency entry keyed by its crate name and pointing at its directory.
//! - `Ownership_Inputs`: the generated-artifact locations, export subpaths,
//!   alias specifiers and consumer packages handed to the ownership map.
//! - `Host`: the one host classification shared with the ownership map.
//!
//! ## Limits
//!
//! - Authored declarations only; discovery of member crates and their manifests
//!   lives in `Collect`. Crate manifests stay authored for their dependency
//!   features/optional flags; only root `[workspace] members` and internal
//!   `[workspace.dependencies]` entries are projected.

/// One authored npm workspace package.
pub struct Package_Spec {
	/// Stable topology key.
	pub Key:&'static str,

	/// npm package name.
	pub Name:&'static str,

	/// Workspace version.
	pub Version:&'static str,

	/// Workspace-relative package directory.
	pub Directory:&'static str,

	/// Workspace-relative `package.json` path.
	pub Manifest:&'static str,

	/// Whether the package is private.
	pub Private:bool,
}

/// Every npm workspace package in topology order.
pub const Packages:&[Package_Spec] = &[
	Package_Spec {
		Key:"Root",

		Name:"@codeeditorland/land",

		Version:"0.0.1",

		Directory:".",

		Manifest:"package.json",

		Private:false,
	},
	Package_Spec {
		Key:"Common",

		Name:"@codeeditorland/common",

		Version:"0.0.1",

		Directory:"Element/Common",

		Manifest:"Element/Common/package.json",

		Private:false,
	},
	Package_Spec {
		Key:"Wind",

		Name:"@codeeditorland/wind",

		Version:"0.0.1",

		Directory:"Element/Wind",

		Manifest:"Element/Wind/package.json",

		Private:false,
	},
	Package_Spec {
		Key:"Sky",

		Name:"@codeeditorland/sky",

		Version:"0.0.1",

		Directory:"Element/Sky",

		Manifest:"Element/Sky/package.json",

		Private:true,
	},
	Package_Spec {
		Key:"Cocoon",

		Name:"@codeeditorland/cocoon",

		Version:"0.0.1",

		Directory:"Element/Cocoon",

		Manifest:"Element/Cocoon/package.json",

		Private:false,
	},
	Package_Spec {
		Key:"Rest",

		Name:"@codeeditorland/rest",

		Version:"0.0.1",

		Directory:"Element/Rest",

		Manifest:"Element/Rest/package.json",

		Private:false,
	},
	Package_Spec {
		Key:"Worker",

		Name:"@codeeditorland/worker",

		Version:"0.0.1",

		Directory:"Element/Worker",

		Manifest:"Element/Worker/package.json",

		Private:false,
	},
	Package_Spec {
		Key:"Echo",

		Name:"@codeeditorland/echo",

		Version:"0.0.1",

		Directory:"Element/Echo",

		Manifest:"Element/Echo/package.json",

		Private:false,
	},
];

/// One authored export rule.
pub struct Export_Spec {
	/// Package key that owns the export map.
	pub Package:&'static str,

	/// Export subpath key.
	pub Subpath:&'static str,

	/// `types` condition target, empty for a plain string target.
	pub Types:&'static str,

	/// `default` condition target or plain string target.
	pub Default:&'static str,
}

/// Projected internal export maps in declaration order.
pub const Exports:&[Export_Spec] = &[
	Export_Spec {
		Package:"Common",

		Subpath:"./Target/Function/*.js",

		Types:"./TypeScript/Function/*.ts",

		Default:"./Target/Function/*.js",
	},
	Export_Spec {
		Package:"Common",

		Subpath:"./Generated/*.js",

		Types:"./TypeScript/Generated/*.ts",

		Default:"./Target/Generated/*.js",
	},
	Export_Spec { Package:"Common", Subpath:"./*", Types:"", Default:"./*" },
	Export_Spec {
		Package:"Wind",

		Subpath:"./Configuration/Defines.js",

		Types:"./Source/Configuration/Defines.ts",

		Default:"./Configuration/Defines.js",
	},
	Export_Spec { Package:"Wind", Subpath:"./*", Types:"", Default:"./*" },
];

/// One authored internal package dependency edge.
pub struct Dependency_Spec {
	/// Package key that declares the edge.
	pub Package:&'static str,

	/// Dependency block (`dependencies` or `devDependencies`).
	pub Group:&'static str,

	/// Target package key.
	pub Target:&'static str,
}

/// Internal package edges projected as workspace-version dependencies.
pub const Dependencies:&[Dependency_Spec] = &[
	Dependency_Spec {
		Package:"Root",

		Group:"devDependencies",

		Target:"Common",
	},
	Dependency_Spec { Package:"Root", Group:"devDependencies", Target:"Rest" },
	Dependency_Spec { Package:"Wind", Group:"dependencies", Target:"Common" },
	Dependency_Spec { Package:"Wind", Group:"dependencies", Target:"Rest" },
	Dependency_Spec { Package:"Sky", Group:"dependencies", Target:"Common" },
	Dependency_Spec { Package:"Sky", Group:"dependencies", Target:"Rest" },
	Dependency_Spec { Package:"Sky", Group:"dependencies", Target:"Wind" },
	Dependency_Spec { Package:"Sky", Group:"dependencies", Target:"Worker" },
	Dependency_Spec { Package:"Cocoon", Group:"dependencies", Target:"Common" },
	Dependency_Spec { Package:"Cocoon", Group:"dependencies", Target:"Rest" },
	Dependency_Spec { Package:"Cocoon", Group:"dependencies", Target:"Wind" },
	Dependency_Spec { Package:"Rest", Group:"dependencies", Target:"Common" },
	Dependency_Spec {
		Package:"Worker",

		Group:"devDependencies",

		Target:"Rest",
	},
];

/// One published internal pin kept verbatim.
pub struct Pin_Spec {
	/// Package key that declares the pin.
	pub Package:&'static str,

	/// Dependency block.
	pub Group:&'static str,

	/// npm package name.
	pub Name:&'static str,

	/// Pinned published specifier.
	pub Specifier:&'static str,
}

/// Published `@codeeditorland/*` pins that are not workspace links.
pub const External_Pins:&[Pin_Spec] = &[
	Pin_Spec {
		Package:"Echo",

		Group:"dependencies",

		Name:"@codeeditorland/common",

		Specifier:"0.0.6",
	},
	Pin_Spec {
		Package:"Rest",

		Group:"optionalDependencies",

		Name:"@codeeditorland/rest-darwin-arm64",

		Specifier:"0.0.1",
	},
	Pin_Spec {
		Package:"Rest",

		Group:"optionalDependencies",

		Name:"@codeeditorland/rest-darwin-x64",

		Specifier:"0.0.1",
	},
	Pin_Spec {
		Package:"Rest",

		Group:"optionalDependencies",

		Name:"@codeeditorland/rest-linux-x64",

		Specifier:"0.0.1",
	},
	Pin_Spec {
		Package:"Rest",

		Group:"optionalDependencies",

		Name:"@codeeditorland/rest-win32-x64",

		Specifier:"0.0.1",
	},
];

/// One authored `compilerOptions.paths` map.
pub struct Tsconfig_Spec {
	/// Workspace-relative `tsconfig*.json` path.
	pub File:&'static str,

	/// Path-mapping key and single target pairs in declaration order.
	pub Paths:&'static [(&'static str, &'static str)],
}

/// The standard source-namespace aliases shared by the base tsconfigs.
pub const Source_Namespace_Paths:&[(&str, &str)] = &[
	("@Asset/*", "./Source/Asset/*"),
	("@Class/*", "./Source/Class/*"),
	("@Component/*", "./Source/Component/*"),
	("@Context/*", "./Source/Context/*"),
	("@Element/*", "./Source/Element/*"),
	("@Function/*", "./Source/Function/*"),
	("@Interface/*", "./Source/Interface/*"),
	("@Layout/*", "./Source/Layout/*"),
	("@Library/*", "./Source/Library/*"),
	("@Notation/*", "./Source/Notation/*"),
	("@Option/*", "./Source/Option/*"),
	("@Page/*", "./Source/pages/*"),
	("@Script/*", "./Source/Script/*"),
	("@Stylesheet/*", "./Source/Stylesheet/*"),
	("@Target/*", "./Source/Target/*"),
	("@Test/*", "./Source/Test/*"),
	("@Type/*", "./Source/Type/*"),
	("@Variable/*", "./Source/Variable/*"),
];

/// Base tsconfigs that carry the shared source-namespace aliases.
pub const Base_Tsconfigs:&[&str] = &[
	"Element/Common/tsconfig.base.json",
	"Element/Echo/tsconfig.base.json",
	"Element/Worker/tsconfig.base.json",
];

/// Projected `compilerOptions.paths` maps in declaration order.
pub const Tsconfigs:&[Tsconfig_Spec] = &[
	Tsconfig_Spec {
		File:"Element/Common/tsconfig.json",

		Paths:&[("@Function/*", "./TypeScript/Function/*")],
	},
	Tsconfig_Spec {
		File:"Element/Sky/tsconfig.json",

		Paths:&[
			(
				"@codeeditorland/common/Target/Function/*",
				"../Common/Target/Function/*",
			),
			(
				"@codeeditorland/common/Generated/*.js",
				"../Common/TypeScript/Generated/*.ts",
			),
			("@Function/*", "../Common/TypeScript/Function/*"),
			(
				"@codeeditorland/rest/Target/Microsoft/VSCode/out/vs/base/common/platform.js",
				"./Source/Types/Upstream/Platform.d.ts",
			),
			(
				"@codeeditorland/rest/Target/Microsoft/VSCode/out/vs/base/common/uri.js",
				"./Source/Types/Upstream/URI.d.ts",
			),
		],
	},
	Tsconfig_Spec {
		File:"Element/Wind/tsconfig.json",

		Paths:&[
			(
				"@codeeditorland/common/Target/Function/*",
				"../Common/Target/Function/*",
			),
			(
				"@codeeditorland/common/Generated/*.js",
				"../Common/TypeScript/Generated/*.ts",
			),
			("@Function/*", "../Common/TypeScript/Function/*"),
			(
				"@codeeditorland/rest/Target/Microsoft/VSCode/out/vs/base/common/uri.js",
				"./Source/Types/Rest/Generated/base/common/uri.d.ts",
			),
			(
				"@codeeditorland/rest/Target/Microsoft/VSCode/out/vs/platform/files/common/files.js",
				"./Source/Types/Upstream/FileSystemProviderErrorCode.d.ts",
			),
			(
				"@codeeditorland/rest/Target/Microsoft/VSCode/out/vs/base/common/glob.js",
				"./Source/Types/Upstream/Glob.d.ts",
			),
			("@codeeditorland/rest/*", "../Rest/*"),
		],
	},
	Tsconfig_Spec {
		File:"Element/Cocoon/tsconfig.json",

		Paths:&[
			(
				"@codeeditorland/common/Target/Function/*",
				"../Common/Target/Function/*",
			),
			(
				"@codeeditorland/common/Generated/*.js",
				"../Common/TypeScript/Generated/*.ts",
			),
			("@codeeditorland/rest/*", "../Rest/*"),
			(
				"vscode",
				"../../Dependency/Microsoft/Dependency/Editor/src/vscode-dts/vscode.d.ts",
			),
		],
	},
];

/// One authored source-alias block.
pub struct Alias_Block_Spec {
	/// Workspace-relative configuration file path.
	pub File:&'static str,

	/// Workspace-relative directory that contains the configuration file.
	pub Directory:&'static str,

	/// Indentation of the alias entries (tabs).
	pub Indent:&'static str,

	/// Alias specifier and workspace-relative target pairs.
	pub Aliases:&'static [(&'static str, &'static str)],
}

/// The Common source aliases shared by the vitest and Astro configurations.
pub const Common_Source_Aliases:&[(&str, &str)] = &[
	(
		"@codeeditorland/common/Target/Function",
		"Element/Common/TypeScript/Function",
	),
	("@codeeditorland/common/Generated", "Element/Common/TypeScript/Generated"),
];

/// Source-alias blocks in declaration order.
pub const Source_Aliases:&[Alias_Block_Spec] = &[
	Alias_Block_Spec {
		File:"Element/Cocoon/vitest.config.ts",

		Directory:"Element/Cocoon",

		Indent:"\t\t\t",

		Aliases:Common_Source_Aliases,
	},
	Alias_Block_Spec {
		File:"Element/Sky/vitest.config.ts",

		Directory:"Element/Sky",

		Indent:"\t\t\t",

		Aliases:Common_Source_Aliases,
	},
	Alias_Block_Spec {
		File:"Element/Wind/vitest.config.ts",

		Directory:"Element/Wind",

		Indent:"\t\t\t",

		Aliases:Common_Source_Aliases,
	},
	Alias_Block_Spec {
		File:"Element/Sky/astro.config.ts",

		Directory:"Element/Sky",

		Indent:"\t\t\t\t",

		Aliases:Common_Source_Aliases,
	},
];

/// One authored ownership input.
pub struct Ownership_Input_Spec {
	/// Workspace-relative generated or exported location.
	pub Path:&'static str,

	/// Element owner name.
	pub Owner:&'static str,

	/// Owning crate name.
	pub Crate:&'static str,

	/// npm package name, empty for a Rust-only location.
	pub Package:&'static str,

	/// Export subpath exposed from the location, empty when none.
	pub Export_Subpath:&'static str,

	/// Source-alias specifier resolving to the location, empty when none.
	pub Alias:&'static str,

	/// Runtime export target, empty when none.
	pub Runtime:&'static str,

	/// Location classification.
	pub Kind:&'static str,

	/// Whether the location holds generated artifacts.
	pub Generated:bool,

	/// Packages that export, alias or import the location.
	pub Consumers:&'static [&'static str],
}

/// Ownership-map inputs in declaration order.
pub const Ownership_Inputs:&[Ownership_Input_Spec] = &[
	Ownership_Input_Spec {
		Path:"Element/Common/TypeScript/Generated",

		Owner:"Common",

		Crate:"Common",

		Package:"@codeeditorland/common",

		Export_Subpath:"./Generated/*.js",

		Alias:"@codeeditorland/common/Generated",

		Runtime:"./Target/Generated/*.js",

		Kind:"GeneratedTypeScript",

		Generated:true,

		Consumers:&["Common", "Sky", "Wind", "Cocoon"],
	},
	Ownership_Input_Spec {
		Path:"Element/Common/TypeScript/Function",

		Owner:"Common",

		Crate:"Common",

		Package:"@codeeditorland/common",

		Export_Subpath:"./Target/Function/*.js",

		Alias:"@codeeditorland/common/Target/Function",

		Runtime:"./Target/Function/*.js",

		Kind:"AuthoredTypeScript",

		Generated:false,

		Consumers:&["Common", "Sky", "Wind", "Cocoon", "Rest"],
	},
	Ownership_Input_Spec {
		Path:"Element/Common/Configuration/Source/Generated",

		Owner:"Common",

		Crate:"Common",

		Package:"",

		Export_Subpath:"",

		Alias:"",

		Runtime:"",

		Kind:"GeneratedRust",

		Generated:true,

		Consumers:&["Common"],
	},
	Ownership_Input_Spec {
		Path:"Element/Wind/Configuration",

		Owner:"Wind",

		Crate:"Wind",

		Package:"@codeeditorland/wind",

		Export_Subpath:"./Configuration/Defines.js",

		Alias:"",

		Runtime:"./Configuration/Defines.js",

		Kind:"GeneratedJavaScript",

		Generated:true,

		Consumers:&["Wind"],
	},
	Ownership_Input_Spec {
		Path:"Element/Wind/Target",

		Owner:"Wind",

		Crate:"Wind",

		Package:"@codeeditorland/wind",

		Export_Subpath:"./*",

		Alias:"",

		Runtime:"./*",

		Kind:"BuildTree",

		Generated:true,

		Consumers:&["Wind"],
	},
	Ownership_Input_Spec {
		Path:"Element/Sky/Source/Generated",

		Owner:"Sky",

		Crate:"Sky",

		Package:"@codeeditorland/sky",

		Export_Subpath:"",

		Alias:"",

		Runtime:"",

		Kind:"GeneratedTypeScript",

		Generated:true,

		Consumers:&["Sky"],
	},
	Ownership_Input_Spec {
		Path:"Element/Cocoon/Source/Protocol/Generated",

		Owner:"Cocoon",

		Crate:"Cocoon",

		Package:"@codeeditorland/cocoon",

		Export_Subpath:"",

		Alias:"",

		Runtime:"",

		Kind:"GeneratedTypeScript",

		Generated:true,

		Consumers:&["Cocoon"],
	},
	Ownership_Input_Spec {
		Path:"Element/Rest/Configuration/Generated",

		Owner:"Rest",

		Crate:"Rest",

		Package:"",

		Export_Subpath:"",

		Alias:"",

		Runtime:"",

		Kind:"GeneratedRust",

		Generated:true,

		Consumers:&["Rest"],
	},
	Ownership_Input_Spec {
		Path:"Element/Rest/Generated",

		Owner:"Rest",

		Crate:"Rest",

		Package:"@codeeditorland/rest",

		Export_Subpath:"",

		Alias:"",

		Runtime:"",

		Kind:"GeneratedArtifacts",

		Generated:true,

		Consumers:&["Rest"],
	},
];

/// Member crates not shared through `[workspace.dependencies]`.
///
/// The two Water examples and the Addon are leaf build targets; `Extension`
/// is reached by `Harness` through a direct relative path dependency. The
/// `Connective`, `Exchange`, `Grove`, `Mountain` and `SideCar` member crates
/// are unreferenced by any member manifest, so they keep no root
/// `[workspace.dependencies]` entry.
pub const Standalone_Crates:&[&str] =
	&[
		"Addon",
		"Connective",
		"ExamplePassthrough",
		"ExampleRecord",
		"Exchange",
		"Extension",
		"Grove",
		"Mountain",
		"SideCar",
	];

/// Whether a member crate is shared through `[workspace.dependencies]`.
pub fn Is_Workspace_Dependency_Crate(Name:&str) -> bool {
	!Standalone_Crates.iter().any(|Each| *Each == Name)
}

/// Whether a dependency section is a member crate dependency block.
pub fn Is_Dependency_Section(Section:&str) -> bool {
	Section == "dependencies"
		|| Section == "build-dependencies"
		|| Section == "dev-dependencies"
}
