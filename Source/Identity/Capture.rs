//! # Identity::Capture: assemble the record a build can state
//!
//! ## What this is
//!
//! The one seam between the derivation and the world: it reads the source
//! snapshot, the dependency resolution and the configuration, takes each
//! domain's digest, and returns the record with the schema and the product the
//! build belongs to.
//!
//! ## Why it exists
//!
//! The build script must be an adapter, not a derivation engine: it prints what
//! this returns. Keeping the assembly here means the same record is produced
//! wherever a build states its identity - a build script today, a
//! self-inspecting verb or another Element tomorrow - and no caller assembles
//! four domains by hand and gets one of them wrong.
//!
//! ## What it refuses
//!
//! - A guessed domain: a source snapshot or lockfile that cannot be read
//!   becomes `Unresolved` with an empty digest, so the build still compiles and
//!   says what it does not know. The reason stays available from that domain's
//!   own reader; the record states the fact, not the sentence.
//! - A guessed configuration: `TARGET`, `HOST` and `PROFILE` are always stated
//!   by the caller that Cargo drives, so their absence means the configuration
//!   cannot be named and the capture refuses rather than inventing a profile.
//! - An invented composition: nothing selects providers yet, so the domain is
//!   `Unresolved` and never a digest of an empty list.
//! - A hardcoded product or version: both come from Cargo's own environment, so
//!   there is no second authority to drift.
//! - A timestamp: nothing here reads the clock.
//!
//! Implementation detail: `Schema` is used by `Fn` alone.

/// The schema this record is written against.
const Schema:u32 = 1;

/// The record this build can state about itself, and the inventory it read.
pub fn Fn<Lookup:Fn(&str) -> Option<String>>(
	Lookup:Lookup,
) -> super::Error::Result::Type<(super::Struct, super::Inventory::Struct)> {
	let Inventory = super::Inventory::Fn()?;

	let Revision = match super::Snapshot::Fn() {
		Ok(Each) => {
			super::Domain::Struct {
				Digest:super::Snapshot::Digest::Fn(&Each),

				Coverage:super::Coverage::Enum::Complete,
			}
		},

		Err(_) => {
			super::Domain::Struct {
				Digest:String::new(),

				Coverage:super::Coverage::Enum::Unresolved,
			}
		},
	};

	let Dependency = match super::Dependency::Fn(&Inventory) {
		Ok(Each) => Each,

		Err(_) => {
			super::Domain::Struct {
				Digest:String::new(),

				Coverage:super::Coverage::Enum::Unresolved,
			}
		},
	};

	let Configuration = super::Configuration::Read::Fn(Lookup)?;

	Ok((
		super::Struct {
			Schema,

			Product:env!("CARGO_PKG_NAME").to_string(),

			Version:env!("CARGO_PKG_VERSION").to_string(),

			Revision,

			Dependency,

			Composition:super::Domain::Struct {
				Digest:String::new(),
				Coverage:super::Coverage::Enum::Unresolved,
			},

			Configuration,
		},
		Inventory,
	))
}
