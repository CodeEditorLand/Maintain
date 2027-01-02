//! # Ownership::Size::Baseline: the typed shrink-only size ratchet baseline
//!
//! ## Contract
//!
//! - `Build(Entries) -> Baseline`: projects measured entries with non-zero
//!   bytes into sorted `(Category, ID, Bytes)` rows and computes the canonical
//!   digest. Only measured entries are projected, so the explicit `Ownership
//!   --AcceptSizeBaseline` writer prunes rows for removed artifacts and records
//!   new artifacts additively; stale rows are ignored by `Check::Evaluate`
//!   until that explicit accept.
//! - `Digest_Of(Entries) -> String`: SHA-256 over sorted
//!   `Category\tID\tBytes\n` lines through `Hosted::Digest::Bytes`.
//! - `From_Rows(Schema, Domain, Version, Digest, Rows) -> Result<Baseline,
//!   String>`: validates schema/domain/version, category labels, uniqueness,
//!   deterministic order and digest; refuses unknown categories or tampered
//!   rows.
//! - `Read(Root) -> Result<Option<Baseline>, String>`: reads the compiled typed
//!   projection at `Contract::Baseline_Relative`; `None` before the first
//!   explicit acceptance, an error when its identity, rows or digest drifted.
//! - `Write(Root, Entries) -> Result<Baseline, String>`: the explicit
//!   `Ownership --AcceptSizeBaseline` writer; renders the typed Rust projection
//!   and writes it atomically through `Hosted::File::Writes::WriteAtomic`. Never called
//!   by `Machine::Emit` or a generator, so growth cannot be accepted silently.
//!
//! ## Limits
//!
//! - Reads and writes only the one typed baseline projection; no JSON, redb or
//!   second cache.
//! - The projection is compiled into the crate through `include!`, so accepting
//!   a new baseline takes effect after the next build; the projection bytes
//!   stay part of the ownership gate inputs.

mod Projection {
	include!(concat!(
		env!("CARGO_MANIFEST_DIR"),
		"/Configuration/Ownership/SizeBaseline.rs"
	));
}

/// Canonical SHA-256 digest over sorted baseline rows.
pub fn Digest_Of(Entries: &[super::Model::Baseline_Entry]) -> String {
	let mut Sorted: Vec<&super::Model::Baseline_Entry> =
		Entries.iter().collect();

	Sorted.sort_by(|Left, Right| {
		(Left.Category, Left.ID.as_str())
			.cmp(&(Right.Category, Right.ID.as_str()))
	});

	let mut Text = String::new();

	for Each in Sorted {
		let _ = write!(
			Text,
			"{}\t{}\t{}\n",
			Each.Category.Label(),
			Each.ID,
			Each.Bytes
		);
	}

	Hosted::Digest::Bytes::Fn(Text.as_bytes())
}

/// Project measured entries into the typed ratchet baseline.
pub fn Build(Entries: &[super::Model::Entry]) -> super::Model::Baseline {
	let mut Rows: Vec<super::Model::Baseline_Entry> = Entries
		.iter()
		.filter(|Each| Each.Bytes > 0)
		.map(|Each| {
			super::Model::Baseline_Entry {
				Category: Each.Category,

				ID: Each.ID.clone(),

				Bytes: Each.Bytes,
			}
		})
		.collect();

	Rows.sort_by(|Left, Right| {
		(Left.Category, Left.ID.as_str())
			.cmp(&(Right.Category, Right.ID.as_str()))
	});

	Rows.dedup_by(|Left, Right| {
		Left.Category == Right.Category && Left.ID == Right.ID
	});

	let mut Baseline = super::Model::Baseline {
		Schema: super::Contract::Baseline_Schema.to_string(),

		Domain: super::Contract::Domain.to_string(),

		Version: super::Contract::Version.to_string(),

		Entries: Rows,

		Digest: String::new(),
	};

	Baseline.Digest = Digest_Of(&Baseline.Entries);

	Baseline
}

/// Validate one baseline identity and row set.
pub fn From_Rows(
	Schema: &str,

	Domain: &str,

	Version: &str,

	Digest: &str,

	Rows: &[(&str, &str, u64)],
) -> Result<super::Model::Baseline, String> {
	if Schema != super::Contract::Baseline_Schema {
		return Err(format!(
			"baseline schema `{Schema}` is not `{}`",
			super::Contract::Baseline_Schema
		));
	}

	if Domain != super::Contract::Domain {
		return Err(format!(
			"baseline domain `{Domain}` is not `{}`",
			super::Contract::Domain
		));
	}

	if Version != super::Contract::Version {
		return Err(format!(
			"baseline version `{Version}` is not `{}`",
			super::Contract::Version
		));
	}

	let mut Entries: Vec<super::Model::Baseline_Entry> = Vec::new();

	for &(Category_Label, ID, Bytes) in Rows {
		let Some(Category) = super::Model::Category::Parse(Category_Label)
		else {
			return Err(format!(
				"unknown size budget category `{Category_Label}` for `{ID}`"
			));
		};

		if Bytes == 0 {
			return Err(format!(
				"size budget baseline row `{}` `{ID}` has zero bytes; accept a positive measurement",
				Category.Label()
			));
		}

		Entries.push(super::Model::Baseline_Entry {
			Category,

			ID: ID.to_string(),

			Bytes,
		});
	}

	let mut Seen: BBTreeSet<(super::Model::Category, &str)> = BBTreeSet::new();

	for Each in &Entries {
		if !Seen.insert((Each.Category, Each.ID.as_str())) {
			return Err(format!(
				"duplicate size budget baseline row `{}` `{}`",
				Each.Category.Label(),
				Each.ID
			));
		}
	}

	drop(Seen);

	let mut Sorted = Entries.clone();

	Sorted.sort_by(|Left, Right| {
		(Left.Category, Left.ID.as_str())
			.cmp(&(Right.Category, Right.ID.as_str()))
	});

	if Sorted != Entries {
		return Err(String::from(
			"size budget baseline rows are not sorted deterministically",
		));
	}

	let Expected = Digest_Of(&Entries);

	if Digest != Expected {
		return Err(format!(
			"baseline digest `{Digest}` does not match its rows (`{Expected}`); regenerate with `{}`",
			super::Contract::Accept_Command
		));
	}

	Ok(super::Model::Baseline {
		Schema: Schema.to_string(),

		Domain: Domain.to_string(),

		Version: Version.to_string(),

		Entries,

		Digest: Digest.to_string(),
	})
}

/// Read and validate the compiled baseline; `None` before first acceptance.
pub fn Read(Root: &Path) -> Result<Option<super::Model::Baseline>, String> {
	let At = Root.join(super::Contract::Baseline_Relative);

	if !Projection::Present {
		return Ok(None);
	}

	let Baseline = From_Rows(
		Projection::Schema,
		Projection::Domain,
		Projection::Version,
		Projection::Digest,
		Projection::Entries,
	)
	.map_err(|Why| format!("{}: {Why}", At.display()))?;

	Ok(Some(Baseline))
}

/// Explicitly accept the current measured inventory as the new baseline.
pub fn Write(
	Root: &Path,

	Current: &[super::Model::Entry],
) -> Result<super::Model::Baseline, String> {
	let Baseline = Build(Current);

	let Text = super::Render::Projection(&Baseline);

	let At = Root.join(super::Contract::Baseline_Relative);

	Hosted::File::Writes::WriteAtomic::Fn(&At, &Text)?;

	let _ = Hosted::Scan::Cache::Invalidate_Any(&At);

	Ok(Baseline)
}

use std::{fmt::Write as _, path::Path};

use bbtree::unsync::BBTreeSet;
