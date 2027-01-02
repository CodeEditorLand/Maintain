//! # Validate::Check::Container_Ownership: one-owner and parallel-shim gates for the Container/Carrier algebra
//!
//! ## Contract
//!
//! - Canonical ownership: the generic
//!   `Carrier`/`Container`/`Sort`/`Entity`/`Kind`/
//!   `Link`/`Facet`/`Channel`/`Placeholder`/`Universe`/`Nest`/`Atom` concepts
//!   are defined once in the domain-neutral Substrate core and re-exported by
//!   `Common::Notice`; one concept has exactly one owner.
//! - Parallel roots and legacy shims fail closed: `SurfaceTaxonomy` (directory
//!   or module), `Surface::Graph`, `Surface::Schema`, `Surface::Closure`, and
//!   any definition of `NoticeCompat`, `NoticeEdge`, `NoticeNode`, `NoticeGap`,
//!   `FacetDescriptor`, `TypedGraph`, `TypedNode` or `TypedEdge` outside the
//!   canonical owner are rejected with the replacement owner named in the
//!   detail.
//! - `Check_Ownership_Rows` enforces the typed ownership row laws: non-empty
//!   concept/symbol, one owner per concept, a re-export from `Common::Notice`,
//!   no parallel root and no legacy shim.
//! - Registered in `Validate/Check.rs` and `Registry::Validators::Fn`; covered by
//!   the generated VerificationMatrix coverage row `container-ownership`; the
//!   negative control `NegativeControlRejectsParallelRootAndLegacyShim` lives
//!   in the module tests.
//!
//! ## Limits
//!
//! - Static source scan of canonical owner candidates and forbidden
//!   paths/symbols; no compile, regeneration or runtime probe.

/// Canonical directories scanned for the Substrate core and Common re-exports.
const Canonical_Roots: &[&str] =
	&["Substrate", "Element/Common/Configuration/Source"];

/// Forbidden legacy/parallel path tokens relative to the Land root.
pub const Forbidden_Paths: &[&str] = &[
	"SurfaceTaxonomy",
	"Surface/Graph.rs",
	"Surface/Schema.rs",
	"Surface/Closure.rs",
	"Surface/Closure/",
	"NoticeCompat",
	"NoticeEdge",
	"NoticeNode",
	"NoticeGap",
	"FacetDescriptor",
	"TypedGraph",
	"TypedNode",
	"TypedEdge",
];

/// Forbidden legacy/parallel symbol definitions outside the canonical owner.
pub const Forbidden_Symbols: &[&str] = &[
	"NoticeCompat",
	"NoticeEdge",
	"NoticeNode",
	"NoticeGap",
	"FacetDescriptor",
	"TypedGraph",
	"TypedNode",
	"TypedEdge",
];

/// Canonical Carrier/Container concepts that need one Substrate owner and a
/// Common re-export.
pub const Required_Concepts: &[&str] = &[
	"Carrier",
	"Container",
	"Sort",
	"Entity",
	"Kind",
	"Link",
	"Facet",
	"Channel",
	"Placeholder",
	"Universe",
	"Nest",
	"Atom",
];

/// One concept ownership row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnershipRow {
	/// Canonical concept or offending path/symbol label.
	pub Concept: String,

	/// Owning file path; empty when no owner exists.
	pub Owner: String,

	/// Canonical symbol name.
	pub Symbol: String,

	/// Whether the concept has a parallel root/shim.
	pub Parallel_Root: bool,

	/// Whether the concept is a legacy shim copy.
	pub Legacy_Shim: bool,

	/// Whether `Common::Notice` re-exports the concept.
	pub Reexported: bool,
}

/// Enforces the one-owner and parallel-shim laws over typed rows.
pub fn Check_Ownership_Rows(Rows: &[OwnershipRow]) -> Vec<String> {
	let mut Errors: Vec<String> = Vec::new();

	let mut Seen: BBTreeMap<String, String> = BBTreeMap::new();

	for Row in Rows {
		if Row.Concept.trim().is_empty() || Row.Symbol.trim().is_empty() {
			Errors.push(String::from(
				"container-ownership: ownership row has an empty Concept or Symbol",
			));

			continue;
		}

		if Row.Parallel_Root {
			Errors.push(format!(
				"container-ownership: `{}` is a parallel root; fold it into the single canonical owner",

				Row.Symbol
			));
		}

		if Row.Legacy_Shim {
			Errors.push(format!(
				"container-ownership: `{}` is a legacy shim; delete it and consume the canonical owner",

				Row.Symbol
			));
		}

		if Row.Owner.trim().is_empty() {
			Errors.push(format!(
				"container-ownership: concept `{}` has no canonical owner",
				Row.Concept
			));
		}

		if !Row.Reexported {
			Errors.push(format!(
				"container-ownership: concept `{}` is not re-exported by Common::Notice",
				Row.Concept
			));
		}

		if let Some(Previous) = Seen.get(&Row.Concept) {
			if !Row.Owner.trim().is_empty() && Previous != &Row.Owner {
				Errors.push(format!(
					"container-ownership: concept `{}` has multiple owners `{Previous}` and `{}`",

					Row.Concept, Row.Owner
				));
			}
		} else if !Row.Owner.trim().is_empty() {
			Seen.insert(Row.Concept.clone(), Row.Owner.clone());
		}
	}

	Errors
}

/// Runs the one-owner and parallel-shim gates.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("container-ownership");

	let Tree_Filter = |Relative: &str| {
		!Is_Test_Path(Relative)
			&& (Relative.contains("Carrier")
				|| Relative.contains("Container")
				|| Relative.contains("Ontology")
				|| Relative.contains("Notice")
				|| Relative.contains("Surface")
				|| Relative.contains("Placeholder"))
	};

	let Files = match Read_Tree(&Root, &["Element", "Substrate"], &Tree_Filter)
	{
		Ok(Files) => Files,

		Err(Why) => {
			Out.Error("readable", &Why);

			return Out;
		},
	};

	let mut Rows: Vec<OwnershipRow> = Vec::new();

	let Notice_Path = "Element/Common/Configuration/Source/Notice.rs";

	let Notice_Text = Files
		.iter()
		.find(|Each| Each.Relative == Notice_Path)
		.map(|Each| Each.Text.as_str())
		.unwrap_or("");

	let mut Reported_Paths: BBTreeSet<String> = BBTreeSet::new();

	for File in &Files {
		if Is_Generated(&File.Text) {
			continue;
		}

		for Token in Forbidden_Paths {
			if File.Relative.contains(Token)
				&& Reported_Paths.insert(File.Relative.clone())
			{
				Rows.push(OwnershipRow {
					Concept: format!("LegacyPath:{Token}"),
					Owner: File.Relative.clone(),
					Symbol: (*Token).to_string(),
					Parallel_Root: true,
					Legacy_Shim: true,
					Reexported: true,
				});
			}
		}

		for Symbol in Forbidden_Symbols {
			if Defines(&File.Text, Symbol) {
				Rows.push(OwnershipRow {
					Concept: format!("LegacySymbol:{Symbol}"),
					Owner: File.Relative.clone(),
					Symbol: (*Symbol).to_string(),
					Parallel_Root: false,
					Legacy_Shim: true,
					Reexported: true,
				});
			}
		}
	}

	let Substrate_Files: Vec<SourceFile> = Files
		.iter()
		.filter(|Each| Each.Relative.starts_with("Substrate/"))
		.cloned()
		.collect();

	let Common_Files: Vec<SourceFile> = Files
		.iter()
		.filter(|Each| {
			Each.Relative.starts_with("Element/Common/Configuration/Source/")
		})
		.cloned()
		.collect();

	for Concept in Required_Concepts {
		let Owners = Owners_Of(&Substrate_Files, Concept);

		let Common_Owners = Owners_Of(&Common_Files, Concept);

		let Reexported = Reexports(Notice_Text, Concept);

		if Owners.is_empty() {
			let Mut_Owners = Common_Owners;

			Rows.push(OwnershipRow {
				Concept: (*Concept).to_string(),
				Owner: Mut_Owners.join(", "),
				Symbol: (*Concept).to_string(),
				Parallel_Root: false,
				Legacy_Shim: !Mut_Owners.is_empty(),
				Reexported,
			});

			continue;
		}

		for Owner in &Owners {
			Rows.push(OwnershipRow {
				Concept: (*Concept).to_string(),
				Owner: Owner.clone(),
				Symbol: (*Concept).to_string(),
				Parallel_Root: Owners.len() > 1 || !Common_Owners.is_empty(),
				Legacy_Shim: !Common_Owners.is_empty(),
				Reexported,
			});
		}
	}

	let Errors = Check_Ownership_Rows(&Rows);

	if Errors.is_empty() {
		Out.Pass(
			"one-owner",

			&format!(
				"{} canonical concept(s) have one Substrate owner and a Common::Notice re-export; no parallel root or legacy shim remains",

				Required_Concepts.len()
			),
		);
	} else {
		for Error in Errors {
			Out.Error("one-owner", &Error);
		}
	}

	Out
}

#[cfg(test)]
mod Test {
	use super::*;

	fn Good(Concept: &str, Owner: &str) -> OwnershipRow {
		OwnershipRow {
			Concept: Concept.to_string(),

			Owner: Owner.to_string(),

			Symbol: Concept.to_string(),

			Parallel_Root: false,

			Legacy_Shim: false,

			Reexported: true,
		}
	}

	#[test]
	fn NegativeControlRejectsParallelRootAndLegacyShim() {
		let Good_Rows = vec![
			Good("Container", "Substrate/Carrier/Source/Container.rs"),
			Good("Carrier", "Substrate/Carrier/Source/Carrier.rs"),
		];

		assert!(Check_Ownership_Rows(&Good_Rows).is_empty());

		let mut Parallel = Good_Rows.clone();

		Parallel.push(Good(
			"Container",
			"Element/Common/Configuration/Source/Container.rs",
		));

		assert!(!Check_Ownership_Rows(&Parallel).is_empty());

		let mut Shim = Good_Rows.clone();

		Shim[0].Legacy_Shim = true;

		assert!(!Check_Ownership_Rows(&Shim).is_empty());

		let mut Root = Good_Rows.clone();

		Root[0].Parallel_Root = true;

		assert!(!Check_Ownership_Rows(&Root).is_empty());

		let mut Un_Reexported = Good_Rows.clone();

		Un_Reexported[0].Reexported = false;

		assert!(!Check_Ownership_Rows(&Un_Reexported).is_empty());

		let mut Un_Owned = Good_Rows.clone();

		Un_Owned[0].Owner.clear();

		assert!(!Check_Ownership_Rows(&Un_Owned).is_empty());
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use ::ValidateModel::{Options, Report};

use super::Container_Scan::{
	Defines,
	Is_Generated,
	Is_Test_Path,
	Owners_Of,
	Read_Tree,
	Reexports,
	SourceFile,
};
