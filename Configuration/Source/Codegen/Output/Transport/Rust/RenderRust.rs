//! # Codegen::Output::Transport::Rust::RenderRust: render the generated Rust manifest module
//!
//! ## Contract
//!
//! - `Fn(Model:&Project::Model) -> String`: render the Rust manifest module
//!   `Element/Mountain/Configuration/Generated/Transport/Manifest.rs` from the
//!   derived `Project::Model` as `quote!` tokens printed through
//!   `Hosted::Code::Pretty`: `ENTRY_COUNT`, `CHANNEL_COUNT`,
//!   `CLASSIFIED_COUNT`, the `Classified` row struct and `CLASSIFIED` const,
//!   `Entries()` and `Channels()` functions that reserve the `Vec` and fill it
//!   through private row-chunk helper functions (never a `vec![...]` array
//!   literal, whose whole array lives in one stack frame and overflows a 2 MiB
//!   Tokio worker stack at the current table sizes) over the
//!   `Common::Transport::Manifest::Entry` types, and `Catalog()`.
//! - `MUST` reuse the `Common::Transport::Manifest::Entry` types and spellings
//!   (`Wire::AsStr`, `Plane::AsStr`, `PriorityName`) rather than a second enum
//!   table.
//! - `MUST NOT` splice the Rust text by hand: every item is a token tree built
//!   with `quote!` and formatted by `prettyplease` (mechanism:
//!   `Hosted::Code::Pretty::Fn`).
//!
//! ## Limits
//!
//! - The Rust entries and channels are functions, not consts, because
//!   `Entry::Transports`, `Channel::Methods` and `Channel::Events` are owned
//!   vectors; only the classified rows are a const table.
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

	// A single array literal (or a single function holding every row
	// temporary) puts the whole table in one debug stack frame. At 2,125
	// entries x ~732 bytes that is ~1.5 MiB and overflows the 2 MiB Tokio
	// worker stack when the schema is compiled lazily on first IPC. Build the
	// rows in small chunk functions instead: each helper frame holds only
	// CHUNK_ROWS entry temporaries, while `Entries()`/`Channels()` only hold
	// the Vec header and the call sequence.
	const CHUNK_ROWS:usize = 32;

	let EntryChunkFunctions:Vec<TokenStream> = Entries
		.chunks(CHUNK_ROWS)
		.enumerate()
		.map(|(Index, Chunk)| {
			let Name = format_ident!("Entries_Chunk_{}", Index);

			let ChunkRows = Chunk.to_vec();

			quote! {
				fn #Name(Rows:&mut Vec<Common::Transport::Manifest::Entry::Entry>) {
					#(Rows.push(#ChunkRows);)*
				}
			}
		})
		.collect();

	let EntryChunkCalls:Vec<TokenStream> = (0..EntryChunkFunctions.len())
		.map(|Index| {
			let Name = format_ident!("Entries_Chunk_{}", Index);

			quote! { #Name(&mut Rows); }
		})
		.collect();

	let ChannelChunkFunctions:Vec<TokenStream> = Channels
		.chunks(CHUNK_ROWS)
		.enumerate()
		.map(|(Index, Chunk)| {
			let Name = format_ident!("Channels_Chunk_{}", Index);

			let ChunkRows = Chunk.to_vec();

			quote! {
				fn #Name(Rows:&mut Vec<Common::Transport::Manifest::Entry::Channel>) {
					#(Rows.push(#ChunkRows);)*
				}
			}
		})
		.collect();

	let ChannelChunkCalls:Vec<TokenStream> = (0..ChannelChunkFunctions.len())
		.map(|Index| {
			let Name = format_ident!("Channels_Chunk_{}", Index);

			quote! { #Name(&mut Rows); }
		})
		.collect();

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

			/// Every classified source row, sorted by source then id.
			pub const CLASSIFIED: &[Classified] = &[#(#Classified),*];

			#(#EntryChunkFunctions)*

			/// Every generated manifest entry, in declaration order.
			pub fn Entries() -> Vec<Common::Transport::Manifest::Entry::Entry> {
				let mut Rows = Vec::with_capacity(#EntryCount);

				#(#EntryChunkCalls)*
				Rows
			}

			#(#ChannelChunkFunctions)*

			/// Every generated manifest channel, in declaration order.
			pub fn Channels() -> Vec<Common::Transport::Manifest::Entry::Channel> {
				let mut Rows = Vec::with_capacity(#ChannelCount);

				#(#ChannelChunkCalls)*
				Rows
			}

			/// The validated manifest catalog.
			///
			/// # Errors
			///
			/// Returns the validation refusal when a row or reference is malformed.
			pub fn Catalog() -> Result<Common::Transport::Manifest::Lookup::Catalog, String> {
				Common::Transport::Manifest::Lookup::Catalog::New(Entries(), Channels())
			}
		},

		super::super::Constants::Header::Const,
	)
}

use proc_macro2::TokenStream;

use quote::{format_ident, quote};

use crate::Derive::Transport::Project;
