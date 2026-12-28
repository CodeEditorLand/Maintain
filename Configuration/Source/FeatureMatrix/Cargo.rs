//! # FeatureMatrix::Cargo: Mountain's declared Cargo features and their cfg gates
//!
//! ## Contract
//!
//! - `Manifest`: Mountain's `[features]` table (name -> implied items), the
//!   `default` member list and the number of `cfg(feature = "...")` /
//!   `cfg!(feature = "...")` occurrences per feature in
//!   `Element/Mountain/Configuration/Source`.
//! - `Read(Root)`: parse the manifest through `toml` and scan the authored Rust
//!   tree once.
//!
//! ## Limits
//!
//! - Counts occurrences, not distinct call sites; a feature referenced only in
//!   `Test/` is not counted as gating production code.
//! - A `feature = "..."` mentioned in a doc comment or string is counted; the
//!   scan is deliberately lexical so it stays dependency-free.

use std::{collections::BTreeMap, path::Path};

/// Mountain's feature table plus cfg-reference counts.
#[derive(Clone, Debug)]
pub struct Manifest {

	pub Features:BTreeMap<String, Vec<String>>,

	pub Default:Vec<String>,

	pub CfgRefs:BTreeMap<String, usize>,
}

impl Manifest {

	/// Whether `Name` is a member of the `default` feature set.
	pub fn Default_Member(&self, Name:&str) -> bool {
		self.Default.iter().any(|Each| Each == Name)
	}

	/// Whether `Name` is implied by the `ReactorBackend` umbrella.
	pub fn Umbrella_Member(&self, Name:&str) -> bool {
		self.Features
			.get("ReactorBackend")
			.map(|Each| Each.iter().any(|Member| Member == Name))
			.unwrap_or(false)
	}

	/// Number of `cfg(feature = "<Name>")` occurrences in Mountain's source.
	pub fn Refs(&self, Name:&str) -> usize {
		*self.CfgRefs.get(Name).unwrap_or(&0)
	}
}

/// Read Mountain's `[features]` table and scan its source for cfg gates.
///
/// # Errors
///
/// Returns a message naming the manifest or tree when it cannot be read or
/// parsed.
pub fn Read(Root:&Path) -> Result<Manifest, String> {

	let At = Root.join(super::Contract::MountainManifest);

	let Text = std::fs::read_to_string(&At)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	let Value:toml::Value = toml::from_str(&Text)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	let Table = Value
		.get("features")
		.and_then(toml::Value::as_table)
		.ok_or_else(|| format!("{}: missing [features] table", At.display()))?;

	let Features:BTreeMap<String, Vec<String>> = Table
		.iter()
		.map(|(Name, Value)| {
			let Items = Value
				.as_array()
				.map(|Each| {
					Each.iter()
						.filter_map(toml::Value::as_str)
						.map(str::to_string)
						.collect()
				})
				.unwrap_or_default();

			(Name.clone(), Items)
		})
		.collect();

	let Default = Features.get("default").cloned().unwrap_or_default();

	let CfgRefs = Cfg_Refs(&Root.join(super::Contract::MountainSource))?;

	Ok(Manifest { Features, Default, CfgRefs })
}

/// Count `feature = "<Name>"` occurrences in every Rust source under `At`.
fn Cfg_Refs(At:&Path) -> Result<BTreeMap<String, usize>, String> {

	let mut Out:BTreeMap<String, usize> = BTreeMap::new();

	let mut Pending = vec![At.to_path_buf()];

	while let Some(Dir) = Pending.pop() {
		let Entries = std::fs::read_dir(&Dir)
			.map_err(|Cause| format!("{}: {Cause}", Dir.display()))?;

		for Entry in Entries.flatten() {
			let Path = Entry.path();

			if Path.is_dir() {
				Pending.push(Path);

				continue;
			}

			if Path.extension().and_then(|Each| Each.to_str()) != Some("rs") {
				continue;
			}

			let Text = std::fs::read_to_string(&Path)
				.map_err(|Cause| format!("{}: {Cause}", Path.display()))?;

			let Bytes = Text.as_bytes();

			let Needle = b"feature";

			let mut From = 0;

			while let Some(Offset) = Find(&Bytes[From..], Needle) {
				let Start = From + Offset;

				let Mut = Start + Needle.len();

				// Skip identifiers such as `features` or `some_feature`.
				let Preceding_Ok = Start == 0
					|| !(Bytes[Start - 1].is_ascii_alphanumeric()
						|| Bytes[Start - 1] == b'_');

				let Following_Ok = Mut >= Bytes.len()

					|| !(Bytes[Mut].is_ascii_alphanumeric()
						|| Bytes[Mut] == b'_');

				if !Preceding_Ok || !Following_Ok {
					From = Mut;

					continue;
				}

				let mut Index = Mut;

				while Index < Bytes.len() && Bytes[Index].is_ascii_whitespace()

				{
					Index += 1;
				}

				if Index >= Bytes.len() || Bytes[Index] != b'=' {
					From = Mut;

					continue;
				}

				Index += 1;

				while Index < Bytes.len() && Bytes[Index].is_ascii_whitespace()

				{
					Index += 1;
				}

				if Index >= Bytes.len() || Bytes[Index] != b'"' {
					From = Mut;

					continue;
				}

				let Name_Start = Index + 1;

				let mut End = Name_Start;

				while End < Bytes.len() && Bytes[End] != b'"' {
					End += 1;
				}

				if End > Name_Start {
					if let Ok(Name) =
						std::str::from_utf8(&Bytes[Name_Start..End])

					{
						*Out.entry(Name.to_string()).or_insert(0) += 1;
					}
				}

				From = End;
			}
		}
	}

	Ok(Out)
}

/// First occurrence of `Needle` in `Haystack`.
fn Find(Haystack:&[u8], Needle:&[u8]) -> Option<usize> {

	Haystack.windows(Needle.len()).position(|Each| Each == Needle)
}
