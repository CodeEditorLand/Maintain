//! # Codegen::Output::Transport::Rust::RenderRust: render the generated Rust manifest module
//!
//! ## Contract
//!
//! - `Fn(Model:&Project::Model) -> String`: render the Rust manifest module
//!   `Element/Mountain/Configuration/Generated/Transport/Manifest.rs` from the
//!   derived `Project::Model` as `quote!` tokens printed through
//!   `Hosted::Code::Pretty`: `ENTRY_COUNT`, `CHANNEL_COUNT`,
//!   `CLASSIFIED_COUNT`, the `Classified` row struct with its const `New`
//!   constructor, the `CLASSIFIED` const, the compact borrowed `RAW_ENTRIES`
//!   and `RAW_CHANNELS` const tables over
//!   `Common::Transport::Manifest::Entry::Compact`, the thin `Entries()` and
//!   `Channels()` wrappers that delegate to the Common compact builder, and
//!   `Catalog()`.
//! - `MUST` keep the `use` aliases at the end of the generated module so the
//!   rows never repeat the `Common::Transport::Manifest::Entry` paths.
//! - `MUST` reuse the `Common::Transport::Manifest::Entry` types and spellings
//!   (`Wire::AsStr`, `Plane::AsStr`, `PriorityName`) rather than a second enum
//!   table.
//! - `MUST NOT` splice the Rust text by hand: every item is a token tree built
//!   with `quote!` and formatted by `prettyplease` (mechanism:
//!   `Hosted::Code::Pretty::Fn`).
//!
//! ## Limits
//!
//! - The compact tables are borrowed static rows (`&'static str`, Copy enums
//!   and `&'static` slices); `Entries()` and `Channels()` still build the
//!   owned rows one row at a time because `Entry::Transports`,
//!   `Channel::Methods` and `Channel::Events` are owned vectors.
//! - Does not validate the rendered Rust; `Run::Fn` parses it with `syn`.

/// Render the generated Rust manifest module.
pub fn Fn(Model:&Project::Model::Struct) -> String {

	let Entries:Vec<TokenStream> =
		Model.Entries.iter().map(super::Entry::Fn).collect();

	let Channels:Vec<TokenStream> =
		Model.Channels.iter().map(super::Channel::Fn).collect();

	let Classified:Vec<TokenStream> =
		Model.Classified.iter().map(super::Classified::Fn).collect();

	let EntryCount = Model.Entries.len();

	let ChannelCount = Model.Channels.len();

	let ClassifiedCount = Model.Classified.len();

	Hosted::Code::Pretty::Fn(
		quote! {
			/// The number of generated manifest entries.
			pub const ENTRY_COUNT: usize = #EntryCount;

			/// The number of generated manifest channels.
			pub const CHANNEL_COUNT: usize = #ChannelCount;

			/// The number of classified source rows.
			pub const CLASSIFIED_COUNT: usize = #ClassifiedCount;

			/// One classified source row that is not a manifest row.
			#[derive(Clone, Copy, Debug)]
			pub struct Classified {
				/// The source table (`EffectClaim`, `WaterRPC`, `WaterRoute`, ...).
				pub Source: &'static str,
				/// The source row identifier.
				pub ID: &'static str,
				/// Why the row is not a manifest row.
				pub Reason: &'static str,
			}

			impl Classified {
				/// A classified source row.
				pub const fn New(
					Source: &'static str,
					ID: &'static str,
					Reason: &'static str,
				) -> Self {
					Self { Source, ID, Reason }
				}
			}

			/// Every classified source row, sorted by source then id.
			pub const CLASSIFIED: &[Classified] = &[#(#Classified),*];

			/// Every generated manifest entry in compact borrowed form, in
			/// declaration order.
			pub const RAW_ENTRIES: &[CompactEntry] = &[#(#Entries),*];

			/// Every generated manifest channel in compact borrowed form, in
			/// declaration order.
			pub const RAW_CHANNELS: &[CompactChannel] = &[#(#Channels),*];

			/// Every generated manifest entry, in declaration order.
			pub fn Entries() -> Vec<Entry> {
				CompactBuild::Entries::Fn(RAW_ENTRIES)
			}

			/// Every generated manifest channel, in declaration order.
			pub fn Channels() -> Vec<Channel> {
				CompactBuild::Channels::Fn(RAW_CHANNELS)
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

			use Common::Transport::Manifest::Entry::Compact::Channel::Struct as CompactChannel;

			use Common::Transport::Manifest::Entry::Compact::Entry::Struct as CompactEntry;

			use Common::Transport::Manifest::Entry::Compact::Reference::{
				EffectClaim as CompactEffectClaim,

				Handler as CompactHandler,

				Proxy as CompactProxy,

				Shape as CompactShape,
			};

			use Common::Transport::Manifest::Entry::{
				Channel, ChannelKind, Direction, Entry, Kind, Plane, ShapeSource, Wire,
			};

			use Common::Transport::Manifest::Lookup::Catalog as LookupCatalog;
		},

		super::super::Constants::Header::Const,
	)
}

use proc_macro2::TokenStream;

use quote::quote;

use crate::Derive::Transport::Project;
