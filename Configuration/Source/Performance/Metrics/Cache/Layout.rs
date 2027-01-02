//! # Performance::Metrics::Cache::Layout: shared cache family layout, size accounting and collection rows
//!
//! ## Contract
//!
//! - `Struct`: one shared cache family's on-disk layout, size accounting and
//!   last collection summary from `Hosted::Cache::{Layout, Usage, Metadata}`.
//! - `Rows(Root) -> Vec<Struct>`: measures every shared cache family's layout,
//!   usage and metadata at `Root`.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// One shared cache family's on-disk layout, size accounting and last
/// collection summary from `Hosted::Cache::{Layout, Usage, Metadata}`.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	/// Family directory name (`Layout::Kind::Directory`).
	pub Kind: String,

	/// Fixed manager namespace when the family owns one.
	pub Namespace: Option<String>,

	/// Environment prefix for family limits when it owns one.
	pub Limits_Prefix: Option<String>,

	/// Whether the family directory or metadata exists on disk.
	pub Present: bool,

	pub Entries: u64,

	pub Entry_Bytes: u64,

	pub Objects: u64,

	pub Object_Bytes: u64,

	pub Trees: u64,

	pub Tree_Bytes: u64,

	pub Leases: u64,

	pub Lease_Bytes: u64,

	pub Other: u64,

	pub Other_Bytes: u64,

	pub Total_Files: u64,

	pub Total_Bytes: u64,

	/// Recorded collection passes from the shared metadata summary.
	pub Collects: u64,

	/// Last collection timestamp in Unix milliseconds.
	pub Updated: u64,

	pub Last_Evicted: u64,

	pub Last_Expired: u64,

	pub Last_Corrupt_Removed: u64,

	pub Last_Temps_Removed: u64,

	pub Last_Objects_Removed: u64,
}

/// Measure every shared cache family's layout, usage and metadata at `Root`.
pub fn Rows(Root: &std::path::Path) -> Vec<Struct> {
	Hosted::Cache::Layout::All()
		.iter()
		.map(|Kind| {
			let Directory = Hosted::Cache::Layout::Directory(Root, *Kind);

			let Usage = Hosted::Cache::Usage::Scan(&Directory);

			let Metadata = Hosted::Cache::Metadata::Read(&Directory);

			Struct {
				Kind: Kind.Directory().to_string(),

				Namespace: Kind.Namespace().map(str::to_string),

				Limits_Prefix: Kind.Limits_Prefix().map(str::to_string),

				Present: Directory.is_dir() || Metadata.is_some(),

				Entries: Usage.Entries,

				Entry_Bytes: Usage.Entry_Bytes,

				Objects: Usage.Objects,

				Object_Bytes: Usage.Object_Bytes,

				Trees: Usage.Trees,

				Tree_Bytes: Usage.Tree_Bytes,

				Leases: Usage.Leases,

				Lease_Bytes: Usage.Lease_Bytes,

				Other: Usage.Other,

				Other_Bytes: Usage.Other_Bytes,

				Total_Files: Usage.Total_Files,

				Total_Bytes: Usage.Total_Bytes,

				Collects: Metadata
					.as_ref()
					.map(|Each| Each.Collects)
					.unwrap_or(0),

				Updated: Metadata
					.as_ref()
					.map(|Each| Each.Updated)
					.unwrap_or(0),

				Last_Evicted: Metadata
					.as_ref()
					.map(|Each| Each.Last_Evicted)
					.unwrap_or(0),

				Last_Expired: Metadata
					.as_ref()
					.map(|Each| Each.Last_Expired)
					.unwrap_or(0),

				Last_Corrupt_Removed: Metadata
					.as_ref()
					.map(|Each| Each.Last_Corrupt_Removed)
					.unwrap_or(0),

				Last_Temps_Removed: Metadata
					.as_ref()
					.map(|Each| Each.Last_Temps_Removed)
					.unwrap_or(0),

				Last_Objects_Removed: Metadata
					.as_ref()
					.map(|Each| Each.Last_Objects_Removed)
					.unwrap_or(0),
			}
		})
		.collect()
}
