//! # Codegen::Generator::DirectoryFence::Constants::Targets: the three generated fence targets
//!
//! ## Contract
//!
//! - `Const`: the three per-owner fence files generated from the shared
//!   `Runtime::Walk::Skip` lists: Maintain `Gate::Shell`, Maintain
//!   `Launch::Watcher` and Exchange `Atlas`.
//!
//! ## Limits
//!
//! - Order is deterministic and matches the projection order.

/// The three per-owner directory fence files.
pub const Const:&[super::super::Target::Struct] = &[
	super::super::Target::Struct {
		Path:"Element/Maintain/Configuration/Source/Gate/Shell/Skip.rs",

		Header:"Gate::Shell::Skip: directory names never walked",

		Visibility:"pub const",

		Wrapper:false,
	},
	super::super::Target::Struct {
		Path:"Element/Maintain/Configuration/Source/Run/Lifecycle/Process/Orchestrate/Launch/Watcher/Skip.rs",

		Header:"Watcher::Skip: directories the hot-reload watcher never follows",

		Visibility:"pub const",

		Wrapper:true,
	},
	super::super::Target::Struct {
		Path:"Element/Exchange/Configuration/Source/Atlas/Skip.rs",

		Header:"LibraryExchange::Atlas::Skip: directories never walked",

		Visibility:"pub(super) const",

		Wrapper:false,
	},
];
