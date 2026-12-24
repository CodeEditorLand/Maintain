//! # Codegen::Output::Transport::Rust::RenderRust: render the generated Rust manifest module
//!
//! ## Contract
//!
//! - `Fn(Model:&Project::Model) -> String`: render the Rust manifest module
//!   `Element/Mountain/Configuration/Generated/Transport/Manifest.rs` from the
//!   derived `Project::Model`: `ENTRY_COUNT`, `CHANNEL_COUNT`,
//!   `CLASSIFIED_COUNT`, the `Classified` row struct and `CLASSIFIED` const,
//!   `Entries()` and `Channels()` functions over the
//!   `Common::Transport::Manifest::Entry` types, and `Catalog()`.
//! - `MUST` reuse the `Common::Transport::Manifest::Entry` types and spellings
//!   (`Wire::AsStr`, `Plane::AsStr`, `PriorityName`) rather than a second enum
//!   table.
//!
//! ## Limits
//!
//! - The Rust entries and channels are functions, not consts, because
//!   `Entry::Transports`, `Channel::Methods` and `Channel::Events` are owned
//!   vectors; only the classified rows are a const table.
//! - Does not validate the rendered Rust; `Run::Fn` parses it with `syn`.

/// Render the generated Rust manifest module.
pub fn Fn(Model:&Project::Model::Struct) -> String {
	let mut Out =
		String::from(super::super::Constants::Header::Const);

	Out.push_str("\n/// The number of generated manifest entries.\n");

	Out.push_str(&format!(
		"pub const ENTRY_COUNT:usize = {}usize;\n\n",
		Model.Entries.len()
	));

	Out.push_str("/// The number of generated manifest channels.\n");

	Out.push_str(&format!(
		"pub const CHANNEL_COUNT:usize = {}usize;\n\n",
		Model.Channels.len()
	));

	Out.push_str("/// The number of classified source rows.\n");

	Out.push_str(&format!(
		"pub const CLASSIFIED_COUNT:usize = {}usize;\n\n",
		Model.Classified.len()
	));

	Out.push_str(
		"/// One classified source row that is not a manifest row.\n\
		 #[derive(Clone, Copy, Debug)]\n\
		 pub struct Classified {\n\
		 \t/// The source table (`EffectClaim`, `WaterRPC`, `WaterRoute`, ...).\n\
		 \tpub Source:&'static str,\n\
		 \t/// The source row identifier.\n\
		 \tpub ID:&'static str,\n\
		 \t/// Why the row is not a manifest row.\n\
		 \tpub Reason:&'static str,\n\
		 }\n\n\
		 /// Every classified source row, sorted by source then id.\n\
		 pub const CLASSIFIED:&[Classified] = &[\n",
	);

	for Row in &Model.Classified {
		Out.push_str(&super::Classified::Fn(Row));

		Out.push('\n');
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"/// Every generated manifest entry, in declaration order.\n\
		 pub fn Entries() -> Vec<Common::Transport::Manifest::Entry::Entry> {\n\
		 \tvec![\n",
	);

	for Row in &Model.Entries {
		Out.push_str(&super::Entry::Fn(Row));

		Out.push_str(",\n");
	}

	Out.push_str("\t]\n}\n\n");

	Out.push_str(
		"/// Every generated manifest channel, in declaration order.\n\
		 pub fn Channels() -> Vec<Common::Transport::Manifest::Entry::Channel> {\n\
		 \tvec![\n",
	);

	for Row in &Model.Channels {
		Out.push_str(&super::Channel::Fn(Row));

		Out.push_str(",\n");
	}

	Out.push_str("\t]\n}\n\n");

	Out.push_str(
		"/// The validated manifest catalog.\n\
		 ///\n\
		 /// # Errors\n\
		 ///\n\
		 /// Returns the validation refusal when a row or reference is malformed.\n\
		 pub fn Catalog() -> Result<Common::Transport::Manifest::Lookup::Catalog, String> {\n\
		 \tCommon::Transport::Manifest::Lookup::Catalog::New(Entries(), Channels())\n\
		 }\n",
	);

	Out
}

use crate::Derive::Transport::Project;
