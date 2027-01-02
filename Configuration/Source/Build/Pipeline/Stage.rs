//! # Build::Pipeline::Stage: closed semantic stage enum and DAG accessor leaves
//!
//! ## Contract
//!
//! - `Enum`: the closed semantic stage set shared by the normal build
//!   (`Selection::Enum::Build`) and post-regeneration
//!   (`Selection::Enum::Regenerate`).
//! - Method leaves (`All`, `Descriptors`, `Descriptor`, `From_ID`, `ID`,
//!   `Checkpoint_Key`, `Label`, `Owner`, `Command`, `Green`, `Red`, `Order`,
//!   `Dependencies`, `Inputs`, `Outputs`, `Owner_Inputs`, `Generator`,
//!   `Container`, `Containers`) implement the accessors on `Enum`.
//! - Const leaf `All_Stages` holds the declaration-order stage table.
//!
//! ## Limits
//!
//! - Declaration and method children only; each child owns its contract.

/// One semantic stage in the unified build/regeneration DAG.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Enum {
	/// Run `Rest Fact` and publish the typed fact rows.
	RestInspectFact,

	/// Validate producer/stage ordering before any emit.
	OrderCheck,

	/// Verify the Rest fact snapshot and auto-regenerate it when stale.
	Facts,

	/// Run every code generator in `Codegen::Engine::All`.
	Codegen,

	/// Emit every selected catalog derivation in producer order.
	Derivations,

	/// Publish the derived StateAuthority rows into `Target/Knowledge.redb`.
	StateAuthorityPublish,

	/// Publish the typed generation-registry rows into `Target/Knowledge.redb`.
	RegistryProjectionPublish,


	/// Compact `Target/Knowledge.redb` as the pre-Gate settle.
	StoreCompact,

	/// Run the shared gate harness; every outcome must pass.
	Gate,


	/// Refresh the generated build manual.
	Manual,
}

pub mod All;

pub mod All_Stages;

pub mod Checkpoint_Key;

pub mod Command;

pub mod Container;

pub mod Containers;

pub mod Dependencies;

pub mod Descriptor;

pub mod Descriptors;

pub mod From_ID;

pub mod Generator;

pub mod Green;

pub mod ID;

pub mod Inputs;

pub mod Label;

pub mod Order;

pub mod Outputs;

pub mod Owner;

pub mod Owner_Inputs;

pub mod Red;
