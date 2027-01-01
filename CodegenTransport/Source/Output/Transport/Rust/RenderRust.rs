//! # CodegenTransport::Output::Transport::Rust::RenderRust: render the generated Rust manifest module
//!
//! ## Contract
//!
//! - `Fn(Model:&Project::Model) -> String`: render the Rust manifest module
//!   `Element/Mountain/Configuration/Generated/Transport/Manifest.rs` from the
//!   derived `Project::Model` as `quote!` tokens printed through
//!   `Hosted::Code::Pretty`: `ENTRY_COUNT`, `CHANNEL_COUNT`, one shared private
//!   `STRINGS` pool, the packed `ENTRY_COLUMNS` and `CHANNEL_COLUMNS` const
//!   tables over
//!   `Common::Transport::Manifest::Entry::Compact::Columns`, the thin
//!   `Entries()` and `Channels()` wrappers that delegate to the Common compact
//!   builder and return canonical `EntryRow`/`ChannelRow` Container rows, the
//!   generated `EntryRow`/`ChannelRow` aliases, and `Catalog()`.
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
pub fn Fn(Model:&Project::Model::ProjectModelRow) -> String {

	let mut Table = super::Table::RustTable::New();

	super::Entry::Fn(&Model.Entries, &mut Table);

	let EntryColumns:Vec<TokenStream> = Table
		.Columns()
		.iter()
		.map(|(Name, Values)| {
			let Name = format_ident!("{}", Name);

			quote! { #Name: #Values }
		})
		.collect();

	Table.Clear_Columns();

	super::Channel::Fn(&Model.Channels, &mut Table);

	let ChannelColumns:Vec<TokenStream> = Table
		.Columns()
		.iter()
		.map(|(Name, Values)| {
			let Name = format_ident!("{}", Name);

			quote! { #Name: #Values }
		})
		.collect();

	let Strings = Table.Strings();

	let EntryCount = Model.Entries.len();

	let ChannelCount = Model.Channels.len();

	Hosted::Code::Pretty::Fn(
		quote! {
			/// The number of generated manifest entries.
			pub const ENTRY_COUNT: usize = #EntryCount;

			/// The number of generated manifest channels.
			pub const CHANNEL_COUNT: usize = #ChannelCount;

			/// The shared string pool for the entry and channel tables; index 0 is the empty string.
			const STRINGS: &[&str] = &[#(#Strings),*];

			/// Every generated manifest entry, packed as columns in declaration
			/// order.
			pub const ENTRY_COLUMNS: EntryColumns = EntryColumns {
				Strings: STRINGS,

				#(#EntryColumns),*
			};

			/// Every generated manifest channel, packed as columns in declaration
			/// order.
			pub const CHANNEL_COLUMNS: ChannelColumns = ChannelColumns {
				Strings: STRINGS,

				#(#ChannelColumns),*
			};

			/// Canonical Container row alias for one generated manifest entry.
			pub type EntryRow = Common::Transport::Manifest::Entry::EntryRow;

			/// Canonical Container row alias for one generated manifest channel.
			pub type ChannelRow = Common::Transport::Manifest::Entry::ChannelRow;

			/// Every generated manifest entry Container row, in declaration order.
			pub fn Entries() -> Vec<EntryRow> {
				CompactBuild::Entries::Fn(&ENTRY_COLUMNS)
			}

			/// Every generated manifest channel Container row, in declaration order.
			pub fn Channels() -> Vec<ChannelRow> {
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

			use Common::IPC::Channel::Priority::ChannelPriorityEnum as Priority;

			use Common::Transport::Manifest::Entry::Compact::Build as CompactBuild;

			use Common::Transport::Manifest::Entry::Compact::Columns::Channel::ColumnsChannelRow as ChannelColumns;

			use Common::Transport::Manifest::Entry::Compact::Columns::Entry::ColumnsEntryRow as EntryColumns;

			use Common::Transport::Manifest::Entry::{
				ChannelKind, Direction, Kind, Plane, ShapeSource, Wire,
			};

			use Common::Transport::Manifest::Lookup::Catalog as LookupCatalog;
		},

		super::super::Constants::Header::Const,
	)
}

use proc_macro2::TokenStream;

use quote::{format_ident, quote};

use ::DeriveTransport::Transport::Project;
