//! # Identity::Capture: assemble the record a build can state
//!
//! ## What this is
//!
//! The one seam between the derivation and the world: it reads the source
//! snapshot, the dependency resolution and the configuration, takes each
//! domain's digest, and returns the record with the schema and the product the
//! build belongs to - together with the inventory it read and the readable
//! evidence behind each digest.
//!
//! ## Why it exists
//!
//! The build script must be an adapter, not a derivation engine: it prints what
//! this returns. Keeping the assembly here means the same record is produced
//! wherever a build states its identity - a build script today, a
//! self-inspecting verb or another Element tomorrow - and no caller assembles
//! four domains by hand and gets one of them wrong.
//!
//! The evidence is returned rather than dropped because a digest answers
//! "which" and not "what": a later card that stores identities, and a
//! fine-grained query over one configuration field, both need the readable
//! values the seal was taken over.
//!
//! ## What it refuses
//!
//! - A guessed domain: a source snapshot or lockfile that cannot be read
//!   becomes `Unresolved` with no digest, so the build still compiles and says
//!   what it does not know. The reason stays available from that domain's own
//!   reader; the record states the fact, not the sentence.
//! - A guessed configuration: `TARGET`, `HOST` and `PROFILE` are always stated
//!   by the caller that Cargo drives, so their absence means the configuration
//!   cannot be named and the capture refuses rather than inventing a profile.
//! - An invented composition: nothing selects providers yet, so the domain is
//!   `Unresolved` and never a digest of an empty list.
//! - A hardcoded product or version: both come from Cargo's own environment, so
//!   there is no second authority to drift.
//! - A timestamp: nothing here reads the clock.
//! - A schema or profile the caller chooses: a capture writes `Schema::CURRENT`
//!   under the `Declared` profile, so one binary states one contract.
//!
//! Implementation detail: `Schema`, `Profile` and `Lock` are used by `Fn`
//! alone.

/// The record this build can state about itself, the inventory it read and the
/// evidence behind it.
pub fn Fn<Lookup:Fn(&str) -> Option<String>>(
	Lookup:Lookup,
) -> super::Error::Result::Type<(
	super::Struct,
	super::Inventory::Struct,
	super::Evidence::Struct,
)> {
	let Inventory = super::Inventory::Fn()?;

	let Schema = super::Schema::Type::CURRENT;

	let Profile = super::Profile::Enum::Declared;

	let Lock = Inventory.Lock.clone();

	let (Revision, Snapshot) = match super::Snapshot::Fn() {
		Ok(Each) => {
			(
				super::Coverage::Enum::Complete(super::Snapshot::Digest::Fn(
					Schema, Profile, &Each,
				)),
				Some(Each),
			)
		},

		Err(_) => (super::Coverage::Enum::Unresolved, None),
	};

	let Dependency = match super::Dependency::Fn(Schema, Profile, &Inventory) {
		Ok(Each) => Each,

		Err(_) => super::Coverage::Enum::Unresolved,
	};

	let (Configuration, ConfigurationDomain) =
		super::Configuration::Read::Fn(Schema, Profile, Lookup)?;

	Ok((
		super::Struct {
			Schema,

			Product:env!("CARGO_PKG_NAME").to_string(),

			Version:env!("CARGO_PKG_VERSION").to_string(),

			Revision,

			Dependency,

			Composition:super::Coverage::Enum::Unresolved,

			Configuration:ConfigurationDomain,
		},
		Inventory,
		super::Evidence::Struct {
			Snapshot,

			Configuration:Some(Configuration),

			Lock,
		},
	))
}
