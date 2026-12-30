//! # Build::Driver::CLI::Stage::Server: Build the node server product for a browser profile: `Rest server` owns

/// Build the node server product for a browser profile: `Rest server` owns
/// the compile, the placements, the atomic swap and the `Rest/Tree` publish.
///
/// Refuses a junction that stays waiting or stale after the producer ran when
/// the store exists, naming the profile (mechanism: `Result` from
/// `Store::Runtime::Junction::Close::Fn`); without a store the producer runs
/// directly.
/// Invalidates the `Rest/Tree` reuse marker after a server build: `Rest server`
/// overwrites the shared tree in modules mode, while the marker is owned by
/// `Prepare` for the Tauri products, so a later bundled build must not trust
/// the old marker. The marker key is test-aware (`Prepare`), and a server
/// build receives the same normalized test environment from `Build`.
pub(crate) fn Fn(Name:&str, Environment:&HashMap<String, String>) -> Type<()> {
	let Root = std::env::current_dir().map_err(|Cause| {
		Enum::Command(format!("current directory: {Cause}"))
	})?;

	let Release = crate::Build::Resolution::Profile_Descriptor::Is_Release(
		Name,
		Environment,
	);

	// A Rest-kind profile builds the Rest binary instead of Mountain. The
	// profile's CargoFeatures are filtered to the features Rest itself
	// declares, so a Rest-kind `-reactor` variation compiles Rest with
	// `RestReactorBuild` and a base profile compiles it without. Without this
	// step the profile would publish RestReactorBuild while reusing whatever
	// feature set the previous Rest.exe happened to be built with.
	let Features:Vec<String> = Environment
		.get("CargoFeatures")
		.map(|Each| {
			Each.split(',')
				.map(str::trim)
				.filter(|Feature| !Feature.is_empty())
				.map(str::to_string)
				.collect()
		})
		.unwrap_or_default();

	let mut Rest_Features =
		crate::Build::Resolution::Route::Output::Cargo_Features::Rest_Features(
			&Root, &Features,
		)
		.map_err(|Cause| {
			Enum::Refused(format!("Rest features for profile {Name}: {Cause}"))
		})?;

	// The Rest test stage is compile-time opt-in (`TestStage`, default off).
	// Only an explicitly enabled test axis (which itself requires this
	// Maintain binary to be built with `TestStage`) adds the feature to the
	// Rest build; a product build never compiles test-stage code into Rest.
	let Test_Enabled =
		crate::Build::Driver::CLI::Environment::Test_Build::Read(
			&crate::Build::Driver::CLI::Environment::Test_Build::Effective(
				Environment,
			),
		)
		.map(|Axis| Axis.Is_Enabled())
		.unwrap_or(false);

	if Test_Enabled && !Rest_Features.iter().any(|Each| Each == "TestStage") {
		Rest_Features.push(String::from("TestStage"));
	}

	Ensure_Rest(&Root, Release, &Rest_Features, Name)?;

	let Program = Constructive::Requirement::Binary::Fn("Rest", &Root, Release);

	let Pairs:Vec<(&str, &str)> = Environment
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	println!("\nExecuting: {} server (profile {})", Program, Name);

	let Variant = M!(Environment.get("Product").cloned() |> Default);

	let Engine = Rest_Producer {
		Directory:Root.join("Element/Rest"),

		Environment:Pairs
			.iter()
			.map(|(Key, Value)| (Key.to_string(), Value.to_string()))
			.collect(),

		Program:Program.clone(),
	};

	crate::Build::Driver::CLI::Producer::Close_Tree::Fn(
		&Root.join(Common::Profile::Layout::Build::StoreFile::Const),
		&crate::Build::Driver::CLI::Producer::Tree_Need::Fn(&Variant),
		&Engine,
	)
	.map_err(|Cause| {
		Enum::Refused(format!("Rest/Tree for profile {Name}: {Cause}"))
	})?;

	let Marker = crate::Build::Driver::CLI::Producer::Tree_Marker::Fn(&Root);

	if Marker.exists() {
		let _ = std::fs::remove_file(&Marker);
	}

	// Browser-shell profiles (`Shell=Browser`, `Product=Static`) are packaged
	// from the Rest tree and have no Tauri shell to embed the Sky pages. Stage
	// the Sky output and the Worker runtime under `<Rest tree>/Host/`, then let
	// the Rust `Maintain Serve` owner stage the packaged host entry: the
	// Maintain binary is copied into the non-served `<Rest tree>/Serve/`
	// directory and `<Rest tree>/serve.js` is a thin launcher that runs
	// `Maintain Serve --Root <Rest tree> -- <arguments>`, so the packaged tree
	// serves `/`, `/RestBundle/<variant>/`, `/Static/Bundled/...` and the
	// compiled `/Static/Application/` aliases. Server-product profiles keep
	// their own `serve.js` (`out/server-main.js`) and are left untouched.
	let Browser_Shell =
		Environment.get("LandBundleVariant").map(String::as_str)
			== Some("browser")
			&& Environment.get("Product").map(String::as_str) == Some("Static");

	if Browser_Shell {
		let mut Browser_Environment = Environment.clone();

		// Bundled browser profiles need the Rest workbench bundle before Sky
		// reads `LAND_REST_BUNDLE_MANIFEST`; modules-mode profiles let Sky
		// build its Pack-selected workbench instead and read the compiled Rest
		// tree.
		if Browser_Environment.get("LandBundleMode").map(String::as_str)
			== Some("bundled")
		{
			let Route =
				crate::Build::Resolution::Route::Profile::For_Profile::Fn(
					&Root, Name,
				)?;

			let Decision = crate::Build::Contract::Decision::Resolve::Fn(
				Name,
				Route.as_ref(),
				&Browser_Environment,
			)?;

			let Handoff =
				crate::Build::Transaction::Bundle::Handoff::Ensure::Fn(
					&Root,
					&Decision,
					&mut Browser_Environment,
					&Program,
					Release,
				)?;

			println!(
				"Bundle: {} mode={} variant={} manifest={}",
				Handoff.Build_ID,
				Handoff.Mode,
				Handoff.Variant,
				Handoff.Manifest.display()
			);
		}

		let MaintainBinary =
			Constructive::Requirement::Binary::Fn("Maintain", &Root, Release);

		let StoreBinary =
			Constructive::Requirement::Binary::Fn("Store", &Root, Release);

		Browser_Environment
			.insert(String::from("MaintainBinary"), MaintainBinary.clone());

		Browser_Environment.insert(String::from("StoreBinary"), StoreBinary);

		Browser_Environment.insert(String::from("RestBinary"), Program.clone());

		Browser_Environment
			.insert(String::from("MAINTAIN_CLI_MERGED"), String::from("true"));

		let SkyPairs:Vec<(&str, &str)> = Browser_Environment
			.iter()
			.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
			.collect();

		let SkyArgs = [
			"run",
			"prepublishOnly",
			"--filter=@codeeditorland/sky",
			"--force",
		];

		let SkyCode = Stream::Fn("pnpm", &SkyArgs, &Root, &SkyPairs).map_err(
			|Cause| {
				Enum::Command(format!(
					"Failed to build Sky pages for {Name}: {Cause}"
				))
			},
		)?;

		if SkyCode != 0 {
			return Err(Enum::Command(format!(
				"Sky pages build for {Name} failed with exit code: {SkyCode}"
			)));
		}

		let RestTree = Root.join("Element/Rest/Target/Microsoft/VSCode");

		let Host = RestTree.join("Host");

		Copy_Tree(&Root.join("Element/Sky/Target"), &Host)?;

		for Entry in ["Worker.js", "Worker", "Telemetry"] {
			let Source = Root.join("Element/Worker/Target").join(Entry);

			if !Source.exists() {
				continue;
			}

			let Destination = Host.join(Entry);

			match Source.is_dir() {
				true => Copy_Tree(&Source, &Destination)?,

				false => std::fs::copy(&Source, &Destination).map(|_| ())?,
			}
		}

		println!(
			"Browser host: {}",
			crate::Serve::Launcher::Stage(
				&RestTree,
				Path::new(&MaintainBinary),
			)
			.map_err(|Cause| {
				Enum::Command(format!("Browser host for {Name}: {Cause}"))
			})?
			.display()
		);
	}

	println!(
		"\n{}\nThe server tree is at Element/Rest/Target/Microsoft/VSCode.",
		"Build completed successfully!".green()
	);

	Ok(())
}

/// Replace `To` with a copy of every file under `From`.
fn Copy_Tree(From:&Path, To:&Path) -> std::io::Result<()> {
	if To.exists() {
		std::fs::remove_dir_all(To)?;
	}

	for Each in walkdir::WalkDir::new(From) {
		let Entry = Each?;

		let Target = To.join(match Entry.path().strip_prefix(From) {
			Ok(Each) => Each,

			Err(Cause) => {
				return Err(std::io::Error::new(
					std::io::ErrorKind::Other,
					Cause,
				));
			},
		});

		if Entry.file_type().is_dir() {
			std::fs::create_dir_all(&Target)?;
		} else if Entry.file_type().is_file() {
			if let Some(Parent) = Target.parent() {
				std::fs::create_dir_all(Parent)?;
			}

			std::fs::copy(Entry.path(), &Target)?;
		}
	}

	Ok(())
}

/// Compile the Rest binary with exactly the Rest-declared features the profile
/// selects. Cargo is incremental: a profile that selects the same feature set
/// as the current binary is a no-op, while switching between a base and a
/// `-reactor` Rest-kind profile rebuilds Rest's own crate with the gate on or
/// off.
fn Ensure_Rest(
	Root:&std::path::Path,

	Release:bool,

	Features:&[String],

	Name:&str,
) -> Type<()> {
	let mut Arguments:Vec<String> =
		vec![String::from("build"), String::from("-p"), String::from("Rest")];

	if !Features.is_empty() {
		Arguments.push(String::from("--features"));

		Arguments.push(Features.join(","));
	}

	if Release {
		Arguments.push(String::from("--release"));
	}

	let Borrowed:Vec<&str> = Arguments.iter().map(String::as_str).collect();

	let Jobs = Hosted::Execution::Worker::Cargo_Jobs().to_string();

	let Pairs = [("CARGO_BUILD_JOBS", Jobs.as_str())];

	println!(
		"\nEnsuring Rest binary features [{}] for profile {} ({})",
		Features.join(","),
		Name,
		match Release {
			true => "release",

			false => "debug",
		}
	);

	let Code = ::Runtime::Command::Stream::Measured(
		"Maintain.Cargo",

		"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/Server.rs",

		"cargo",

		&Borrowed,

		Root,

		&Pairs,
	)
	.map_err(|Cause| {
		Enum::Command(format!("Rest build for profile {Name}: {Cause}"))
	})?;

	if Code != 0 {
		return Err(Enum::Command(format!(
			"Rest build for profile {Name} exited {Code}"
		)));
	}

	Ok(())
}

use std::{
	collections::HashMap,
	path::{Path, PathBuf},
};

use colored::Colorize;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Build::Driver::CLI::{
		Compile::{
			Collect_Rewrite_Sources::Fn as Collect_Rewrite_Sources,
			Compile_Cocoon::Fn as Compile_Cocoon,
			Compile_Wind::Fn as Compile_Wind,
			Rest_Rewrite_Digest::Fn as Rest_Rewrite_Digest,
			Wind_IPC_Digest::Fn as Wind_IPC_Digest,
		},
		Environment::{
			Featureless_Defaults::Fn as Featureless_Defaults,
			Prepare_Embedded_Frontend::Fn as Prepare_Embedded_Frontend,
			Publish_Environment::Fn as Publish_Environment,
			Relevant::Fn as Relevant,
			Web::Fn as Web,
		},
		Producer::Rest_Producer::Struct as Rest_Producer,
		Resolve::{
			Build::Fn as Build,
			Dispatch::Fn as Dispatch,
			Route_Profiles::Fn as Route_Profiles,
			Route_Show::Fn as Route_Show,
			VariantBuild::Fn as VariantBuild,
		},
		Size::{Dir_Bytes::Fn as Dir_Bytes, Size::Fn as Size},
		Stage::{
			Execute::Fn as Execute,
			Prepare::Fn as Prepare,
			Stage_Sidecar::Fn as Stage_Sidecar,
			TauriConfigOverride::Fn as TauriConfigOverride,
		},
	},
	CLI::Build::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
};
use ::Runtime::Command::Stream;
use self::Fn as Server;
