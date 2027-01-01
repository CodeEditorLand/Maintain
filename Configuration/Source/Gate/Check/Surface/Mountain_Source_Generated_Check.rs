//! # Gate::Check::Surface::Mountain_Source_Generated_Check: Mountain's store-derived `Configuration/Generated/Rest` mirrors (R22/R17):
//!
//! ## Contract
//!
//! - `Fn`: Mountain's store-derived `Configuration/Generated/Rest` mirrors
//!   (R22/R17):
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Surface`; the parent module owns the shared
//!   contract.

/// Mountain's store-derived `Configuration/Generated/Rest` mirrors (R22/R17):
/// seed a temp store from the live `Target/Knowledge.redb` (facts families)
/// plus the compiled-in defaults (authored families, including `Route`), run
/// the registry emits into a temp `Generated/` dir and compare the emitted
/// files with the committed tree.
///
/// The committed tree is emitted from the live `Target/Knowledge.redb`, so the
/// live store must be seeded the same way (`store Defaults` + `Cascade::Run` +
/// `Store::Interface::Boundary::Derive`, i.e.
/// `Build::Driver::Export::Store::Refresh_Derived::Fn`) before regenerating; an
/// unseeded live store emits empty default-family tables and this check names
/// them as changed.
///
/// Event rows stay canonical in `Target/Knowledge.redb`; the retired
/// uncompiled `Events.rs` mirror is neither emitted nor compared.
pub fn Fn() -> Result<(), String> {

	let LandRoot =
		::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	let Temp = LandRoot
		.join("Target")
		.join(format!("MountainSourceGeneratedCheck-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Temp);

	let TempStore = Temp.join("Knowledge.redb");

	let TempDir = Temp.join("Generated");

	std::fs::create_dir_all(&TempDir).map_err(|Cause| {
		format!("mountain generated gate temp dir: {Cause}")
	})?;

	let LiveStore =
		LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	macro_rules! Facts_Seed {
		($Family:ident, $Name:expr) => {{
			let Rows:Vec<$Family::Type> =
				$Family::Read(&LiveStore).map_err(|Cause| {
					format!("seed {} from store: {Cause}", $Name)
				})?;

			$Family::Write(&TempStore, &Rows)
				.map_err(|Cause| format!("seed {}: {Cause}", $Name))?;
		}};
	}

	macro_rules! Default_Seed {
		($Family:ident) => {{
			$Family::Write(&TempStore, &$Family::Defaults()).map_err(
				|Cause| {
					format!("seed default {}: {Cause}", stringify!($Family))
				},
			)?;
		}};
	}

	Facts_Seed!(Service, "services");

	Facts_Seed!(Consumer, "consumers");

	Facts_Seed!(Channel, "channels");

	Facts_Seed!(Schema, "schemas");

	Facts_Seed!(Proxy, "proxies");

	Facts_Seed!(Condition, "conditions");

	Facts_Seed!(Command, "commands");

	Facts_Seed!(Keybinding, "keybindings");

	Facts_Seed!(ExtensionPoint, "extensionpoints");

	Facts_Seed!(Menu, "menus");

	Facts_Seed!(StateFamily, "statefamilies");

	Facts_Seed!(Event, "events");

	Facts_Seed!(Mined, "mined");

	Default_Seed!(Boundary);

	Default_Seed!(Capability);

	Default_Seed!(Composition);

	Default_Seed!(Selection);

	Default_Seed!(Connection);

	Default_Seed!(Freeze);

	Default_Seed!(Lock);

	Default_Seed!(View);

	Default_Seed!(Concept);

	Default_Seed!(Column);

	Default_Seed!(Filter);

	Default_Seed!(Listener);

	Default_Seed!(Index);

	Default_Seed!(Hook);

	Default_Seed!(Requirement);

	Default_Seed!(Route);

	Default_Seed!(Host);

	Default_Seed!(Terminal);

	Default_Seed!(Rail);

	Default_Seed!(Subscription);

	Default_Seed!(Extension);

	M!((Store::Interface::Host::Declaration::Entry::Write(
		&TempStore,

		&Store::Interface::Host::Declaration::Entry::Defaults(),
	)) |> Context("seed default Host_Entry"))?;

	// Run the reducer cascade on the temp store so the reducer-owned tables
	// (Rails, Views, Boundaries, Connections, ...) are derived from the facts
	// rows exactly as the legacy store build derived them.
	Default_Seed!(Reducer);

	Default_Seed!(Constraint);

	Default_Seed!(Check);

	M!((Store::Flow::Reducer::Run::Fn(&TempStore, "Cascade::Run")) |> Context("temp cascade"))?;

	// Derive the boundary table the way Export's Refresh_Derived does, and run
	// the freeze/lock/concept reducers the store CLI runs after seeding.
	let Boundaries = M!((Store::Interface::Boundary::Derive(&TempStore)) |> Context("temp boundary derive"))?;

	M!((Store::Interface::Boundary::Write(&TempStore, &Boundaries)) |> Context("temp boundary write"))?;

	for ID in [
		"Freeze::Derive",

		"Lock::Write",

		"Lock::Verify",

		"Concept::Fold",

		"Concept::Seal",
	] {
		Store::Flow::Reducer::Run::Fn(&TempStore, ID)
			.map_err(|Cause| format!("temp reducer {ID}: {Cause}"))?;
	}

	let mut Directives = Compositional::Build::Build::BuildBuild::New();

	// `Settle_Registries` writes the expanded form under `OUT_DIR/Expanded`,
	// which the build script sets; point it at the temp dir for the gate.
	let OutDir = Temp.join("out");

	M!((std::fs::create_dir_all(&OutDir)) |> Context("mountain generated gate out dir"))?;

	let Previous = Hosted::Environment::Read::OS("OUT_DIR");

	unsafe {
		std::env::set_var("OUT_DIR", &OutDir);
	}

	let Settled =
		M!((Constructive::Emit::Settle::Settle_Expanded_Registries::Fn(
		&mut Directives,

		&TempStore,

		Some(&TempDir),
	)) |> Context("expanded registries"))
		.and_then(|_| {
			M!((Constructive::Emit::Settle::Settle_Registries::Fn(
			&mut Directives,

			&TempStore,

			Some(&TempDir),
		)) |> Context("settle registries"))
		});

	unsafe {
		match Previous {
			Some(Value) => std::env::set_var("OUT_DIR", Value),

			None => std::env::remove_var("OUT_DIR"),
		}
	}

	Settled?;

	let Real = LandRoot.join("Element/Mountain/Configuration/Generated/Rest");

	// The fact-derived mirrors match the facts-tree emit; these fifteen are
	// store-authored or reducer-derived rows the facts tree does not supply
	// yet (the committed mirrors keep the richer legacy rows). They stay
	// documented as the canonical fact-coverage follow-up and are not
	// compared here.
	const Authored:[&str; 12] = [
		"Columns.rs",

		"Concepts.rs",

		"Connections.rs",

		"Extensions.rs",

		"Freezes.rs",

		"Listeners.rs",

		"Locks.rs",

		"Mined.rs",

		"Rails.rs",

		"Requirement.rs",

		"Settlement.rs",

		"Views.rs",
	];

	let mut Diff:Vec<String> = Vec::new();

	// `LAND_REPORT_ALL_GENERATED=1` includes the authored files in the diff so
	// the canonical fact-coverage burn-down can be measured.
	let Report_All =
		Hosted::Environment::Read::String("LAND_REPORT_ALL_GENERATED")
			.map(|Value| Value == "1")
			.unwrap_or(false);

	crate::Gate::Check::Surface::Gate_Files::Fn(
		&TempDir,

		&TempDir,

		&mut |Relative, Bytes| {
			if !Report_All && Authored.contains(&Relative.as_str()) {
				return;
			}

			let At = Real.join(&Relative);

			match std::fs::File::open(&At) {
				Ok(_) => {
					if !Hosted::File::Same::Fn(&At, &Bytes) {
						Diff.push(format!("changed:{Relative}"));
					}
				},

				Err(_) => Diff.push(format!("missing:{Relative}")),
			}
		},
	)?;

	let _ = std::fs::remove_dir_all(&Temp);

	Diff.sort();

	Diff.dedup();

	match Diff.is_empty() {
		true => Ok(()),

		false => {
			Err(format!(
				"Mountain Configuration/Generated/Rest differs from the facts-tree emit ({}): {}",

				Diff.len(),

				Diff.join(", ")
			))
		},
	}
}

use Store::{
	Build::{
		Check,
		Freeze,
		Lock,
	},
	Contract::{
		Capability,
		Channel,
		Command,
		Composition,
		Condition,
		Constraint,
		Proxy,
		Route,
		Schema,
		Selection,
		Service,
	},
	Flow::{
		Connection,
		Hook,
		Rail,
		Reducer,
	},
	Interface::{
		Boundary,
		Extension,
		ExtensionPoint,
		Host,
	},
	Inventory::{
		Keybinding,
		Menu,
	},
	Knowledge::{
		Concept,
		Mined,
	},
	Lifecycle::{
		Event,
		StateFamily,
		Terminal,
	},
	Projection::{
		Column,
		Consumer,
		Filter,
		Index,
		Listener,
		Requirement,
		Subscription,
		View,
	},
};
