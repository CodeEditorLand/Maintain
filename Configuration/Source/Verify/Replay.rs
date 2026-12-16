//! # Verify::Replay: two trees, byte for byte
//!
//! ## What this is
//!
//! Walks both roots, matches files by relative path, compares their bytes, and
//! reports every divergence it finds up to a cap. The walk is shared with
//! `Receipt`, so "what files exist here" is answered in one place.
//!
//! ## Why it exists
//!
//! A replay that only counts files or compares sizes passes for the wrong
//! reasons. Direct comparison cannot: two byte sequences are equal or they are
//! not, and the report says which.
//!
//! ## What it refuses
//!
//! - A truncated report presented as complete: `Truncated` is part of the
//!   result.
//! - A path compared across separators: relative paths are normalised to `/`,
//!   so a Windows-built tree and a POSIX-built tree compare by the same names.

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use bbtree::unsync::BBTreeMap;

use crate::{Identity::Digest, Verify::Fault};

/// How many divergences are recorded before the report stops collecting them.
pub const Cap:usize = 50;

/// One file that differs between the two trees.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Divergence {
	/// The tree-relative path, normalised to `/`.
	pub Path:String,

	/// The digest in the first tree, or `absent`.
	pub A:String,

	/// The digest in the second tree, or `absent`.
	pub B:String,
}

/// The result of one comparison.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
	/// True when every relative path exists in both trees with equal bytes.
	pub Identical:bool,

	/// How many paths were compared (the union of both trees).
	pub Compared:usize,

	/// The divergences found, up to `Cap`.
	pub Divergences:Vec<Divergence>,

	/// True when more divergences exist than were recorded.
	pub Truncated:bool,
}

/// Compare two trees.
pub fn Fn(A:&Path, B:&Path) -> Result<Report, Fault> {
	let Left = Collect(A)?;

	let Right = Collect(B)?;

	let mut Keys:BTreeSet<&String> = BTreeSet::new();

	for Each in Left.keys().chain(Right.keys()) {
		Keys.insert(Each);
	}

	// Every relative path is its own pair of files, so the reads and the
	// comparison run on the pool and the report is assembled below in sorted
	// key order. Each side is read once here; the digest for a divergence is
	// taken from those same bytes rather than re-reading the file.
	let Ordered:Vec<String> = Keys.iter().map(|Each| (*Each).clone()).collect();

	let Checked:Vec<Option<Divergence>> = crate::Runtime::Pool::Each(
		&Ordered,
		|Key:&String| -> Result<Option<Divergence>, Fault> {
			let L = Left.get(Key);

			let R = Right.get(Key);

			let First = L.map(|At| std::fs::read(At));

			let Second = R.map(|At| std::fs::read(At));

			let Same = match (&First, &Second) {
				(Some(Ok(One)), Some(Ok(Two))) => One == Two,

				_ => false,
			};

			match Same {
				true => Ok(None),

				false => {
					Ok(Some(Divergence {
						Path:Key.clone(),

						A:Show(&First),

						B:Show(&Second),
					}))
				},
			}
		},
	)?;

	let mut Divergences = Vec::new();

	let mut Truncated = false;

	for Each in Checked {
		let Some(Divergence) = Each else {
			continue;
		};

		if Divergences.len() == Cap {
			Truncated = true;

			break;
		}

		Divergences.push(Divergence);
	}

	Ok(Report {
		Identical:Divergences.is_empty(),

		Compared:Keys.len(),

		Divergences,

		Truncated,
	})
}

/// The digest of one side, or `absent` when the path is missing.
fn Show(Side:&Option<std::io::Result<Vec<u8>>>) -> String {
	match Side {
		Some(Ok(Bytes)) => Digest::Type::Fn(Bytes).Text().to_string(),

		Some(Err(_)) => String::from("unreadable"),

		None => String::from("absent"),
	}
}

/// Every file under one root, keyed by its normalised relative path.
///
/// Shared with `Receipt`: a receipt that walked the tree differently from the
/// verifier would compare two different populations and call it a match.
pub fn Collect(Root:&Path) -> Result<BBTreeMap<String, PathBuf>, Fault> {
	if !Root.is_dir() {
		return Err(Fault::Missing(Root.display().to_string()));
	}

	let mut Out = BBTreeMap::new();

	Walk(Root, Root, &mut Out)?;

	Ok(Out)
}

fn Walk(
	Base:&Path,

	One:&Path,

	Into:&mut BBTreeMap<String, PathBuf>,
) -> Result<(), Fault> {
	let Entries = std::fs::read_dir(One)
		.map_err(|Each| Fault::Read(format!("{}: {Each}", One.display())))?;

	for Each in Entries {
		let Each = Each.map_err(|Problem| {
			Fault::Read(format!("{}: {Problem}", One.display()))
		})?;

		let Path = Each.path();

		if Path.is_dir() {
			Walk(Base, &Path, Into)?;
		} else {
			let Relative = Path
				.strip_prefix(Base)
				.unwrap_or(&Path)
				.to_string_lossy()
				.replace('\\', "/");

			Into.insert(Relative, Path);
		}
	}

	Ok(())
}
