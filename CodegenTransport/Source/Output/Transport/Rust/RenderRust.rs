//! # CodegenTransport::Output::Transport::Rust::RenderRust: render the generated Rust manifest module
//!
//! ## Contract
//!
//! - `Fn(Model:&Project::Model) -> String`: render the Rust manifest module
//!   `Element/Mountain/Configuration/Generated/Transport/Manifest.rs` from the
//!   derived `Project::Model` as `quote!` tokens printed through
//!   `Hosted::Code::Pretty`: `ENTRY_COUNT`, `CHANNEL_COUNT`, the private
//!   `ENTRY_STRINGS`/`CHANNEL_STRINGS` pools, the packed `ENTRY_COLUMNS` and
//!   `CHANNEL_COLUMNS` const tables over
//!   `Common::Transport::Manifest::Entry::Compact::Columns`, the thin
//!   `Entries()` and `Channels()` wrappers that delegate to the Common compact
//!   builder, and `Catalog()`.
//! - `MUST` keep the `use` aliases at the end of the generated module so the
//!   columns never repeat the `Common::Transport::Manifest::Entry` paths.
//! - `MUST` reuse the `Common::Transport::Manifest::Entry` types and spellings
//!   (`Wire::AsStr`, `Plane::AsStr`, `PriorityName`) rather than a second enum
//!   table.
//! - `MUST NOT` splice the Rust text by hand: every item is a token tree built
//!   with `quote!` and formatted by `prettyplease` (mechanism:
//!   `Hosted::Code::Pretty::Fn`).
//!
//! ## Limits
//!
//! - The column tables are static data (`Strings` pools, `u16` indices, Copy
//!   enums and flat index lists); `Entries()` and `Channels()` still build the
//!   owned rows one row at a time because `Entry::Transports`,
//!   `Channel::Methods` and `Channel::Events` are owned vectors.
//! - Source rows that are not manifest rows stay in
//!   `DeriveTransport::Transport::Project::Model::Classified` as generation-time
//!   diagnostics; they are not compiled into the Mountain manifest module.
//! - Does not validate the rendered Rust; `Run::Fn` parses it with `syn`.
//! - Entry/channel column `quote!` construction is intentionally serial because
//!   `proc_macro2::TokenStream` is `!Send`/`!Sync` and `Table::Index` mutates
//!   the shared string pool; `Output::Transport::Fn` parallelizes the three
//!   independent output files (manifest Rust, dispatch Rust, dispatch TS)
//!   through `Output::Batch::Bytes` and parses Rust misses on those workers.

/// Render the generated Rust manifest module.
pub fn Fn(Model:&Project::Model::Struct) -> String {
	let EntryTable = super::Entry::Fn(&Model.Entries);

	let ChannelTable = super::Channel::Fn(&Model.Channels);

	let EntryStrings = EntryTable.Strings();

	let ChannelStrings = ChannelTable.Strings();

	let EntryColumns:Vec<TokenStream> = EntryTable
		.Columns()
		.iter()
		.map(|(Name, Values)| {
			let Name = format_ident!("{}", Name);

			quote! { #Name: #Values }
		})
		.collect();

	let ChannelColumns:Vec<TokenStream> = ChannelTable
		.Columns()
		.iter()
		.map(|(Name, Values)| {
			let Name = format_ident!("{}", Name);

			quote! { #Name: #Values }
		})
		.collect();

	let EntryCount = Model.Entries.len();

	let ChannelCount = Model.Channels.len();

	Hosted::Code::Pretty::Fn(
		quote! {
			/// The number of generated manifest entries.
			pub const ENTRY_COUNT: usize = #EntryCount;

			/// The number of generated manifest channels.
			pub const CHANNEL_COUNT: usize = #ChannelCount;

			/// The shared entry string pool; index 0 is the empty string.
			const ENTRY_STRINGS: &[&str] = &[#(#EntryStrings),*];

			/// The shared channel string pool; index 0 is the empty string.
			const CHANNEL_STRINGS: &[&str] = &[#(#ChannelStrings),*];

			/// Every generated manifest entry, packed as columns in declaration
			/// order.
			pub const ENTRY_COLUMNS: EntryColumns = EntryColumns {
				Strings: ENTRY_STRINGS,

				#(#EntryColumns),*
			};

			/// Every generated manifest channel, packed as columns in declaration
			/// order.
			pub const CHANNEL_COLUMNS: ChannelColumns = ChannelColumns {
				Strings: CHANNEL_STRINGS,

				#(#ChannelColumns),*
			};

			/// Every generated manifest entry, in declaration order.
			pub fn Entries() -> Vec<Entry> {
				CompactBuild::Entries::Fn(&ENTRY_COLUMNS)
			}

			/// Every generated manifest channel, in declaration order.
			pub fn Channels() -> Vec<Channel> {
				CompactBuild::Channels::Fn(&CHANNEL_COLUMNS)
			}

			/// The validated manifest catalog.
			///
			/// # Errors
			///
			/// Returns the validation refusal when a row or reference is malformed.
			pub fn Catalog() -> Result<LookupCatalog, String> {
				LookupCatalog::New(Entries(), Channels())
			}

			use Common::IPC::Channel::Priority::Enum as Priority;

			use Common::Transport::Manifest::Entry::Compact::Build as CompactBuild;

			use Common::Transport::Manifest::Entry::Compact::Columns::Channel::Struct as ChannelColumns;

			use Common::Transport::Manifest::Entry::Compact::Columns::Entry::Struct as EntryColumns;

			use Common::Transport::Manifest::Entry::{
				Channel, ChannelKind, Direction, Entry, Kind, Plane, ShapeSource, Wire,
			};

			use Common::Transport::Manifest::Lookup::Catalog as LookupCatalog;
		},
		super::super::Constants::Header::Const,
	)
}

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use ::DeriveTransport::Transport::Project;
