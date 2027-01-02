//! # Ownership::Size::Collect: derive measured artifact and build-output sizes from existing owners
//!
//! ## Contract
//!
//! - `Report(Root) -> Result<Report, String>`: derives the ownership map and
//!   measures every tracked category; `Report_From_Map(Root, &Map)` reuses an
//!   already derived map.
//! - Generated categories come from `Ownership::Collect` artifact rows:
//!   `TypedRust` -> `GeneratedRust`, `TypedTypeScript` ->
//!   `GeneratedTypeScript`, `.redb` artifacts -> `Database` keyed by path, and
//!   every other format -> `Manifest`; generated Rust/TS/manifest bytes are
//!   grouped by producer id.
//! - Authored manifests come from `WorkspaceTopology::Collect::Build`:
//!   workspace package manifests, member `Cargo.toml` manifests, tsconfig files
//!   and source-alias config files, keyed by path.
//! - Bundles come from `Validate::Check::Bundle_DCE::Default_Directories`,
//!   measured as whole directories through the existing
//!   `Build::Driver::CLI::Size::Dir_Bytes`; packages come from
//!   `Build::Driver::CLI::Size::Size::Parts`; databases include
//!   `Common::Profile::Layout::Build::StoreFile` and every `.redb` found under
//!   the shared content-addressed cache root (`Hosted::Cache::Shared::Root`);
//!   shared cache children containing a `.redb` are `Database`, the rest are
//!   `Cache`, with portable `SharedCache/<child>` ids independent of the cache
//!   location.
//! - Artifacts under bundle directories or the shared cache root are skipped
//!   from generated categories so no byte is counted twice.
//! - `MUST` derive every row from declarations and filesystem facts; no
//!   hand-maintained artifact, bundle, package or cache inventory lives here.
//! - `MUST NOT` write anything or run a generator/build; measurement is
//!   metadata and directory-byte reads only.
//!
//! ## Limits
//!
//! - Build outputs exist only after a build; absent directories/files are
//!   skipped and later become additive entries until the baseline is accepted.
//! - Package parts follow the existing `Build::Driver::CLI::Size` product-part
//!   owner; portable `built/` package trees stay owned by `Build::Package`.
//! - Bundle bytes are whole-directory bytes; `Bundle_DCE` still owns the
//!   post-build JS/marker scan and its explicit CLI budget flags.

/// Derive the ownership map and return the measured size report.
pub fn Report(Root: &Path) -> Result<super::Model::Report, String> {
	let Ledger = crate::Registry::Ledger::Fn();

	let Map = super::super::Collect::Build_From(Root, &Ledger)?;

	Report_From_Map(Root, &Map)
}

/// Return the measured size report over an explicit ownership map.
pub fn Report_From_Map(
	Root: &Path,

	Map: &super::super::Model::Map,
) -> Result<super::Model::Report, String> {
	Hosted::Scan::Cache::Bind(Root);

	let mut Seeds: BBTreeMap<
		(super::Model::Category, String),
		super::Model::Entry,
	> = BBTreeMap::new();

	Collect_Generated(Root, Map, &mut Seeds);

	Collect_Manifests(Root, &mut Seeds)?;

	Collect_Bundles(Root, &mut Seeds);

	Collect_Packages(Root, &mut Seeds);

	Collect_Databases(Root, &mut Seeds);

	let Raw: Vec<super::Model::Entry> = Seeds.into_values().collect();

	let Baseline = super::Baseline::Read(Root)?;

	let Today = super::Allowance::Today_UTC();

	let (Entries, mut Findings) = match &Baseline {
		Some(Baseline) => {
			super::Check::Evaluate(
				Baseline,
				&Raw,
				super::Allowance::Allowances,
				&Today,
			)
		},

		None => {
			(
				Raw,
				super::Allowance::Validate(
					super::Allowance::Allowances,
					&Today,
				),
			)
		},
	};

	Findings.sort();

	Ok(super::Model::Report {
		Schema: super::Contract::Schema.to_string(),

		Baseline_Present: Baseline.is_some(),

		Entries,

		Findings,
	})
}

/// Classify one ownership artifact row by format and extension.
pub fn Category_Of(Format: &str, Path: &str) -> super::Model::Category {
	if Format == "TypedRust" {
		return super::Model::Category::GeneratedRust;
	}

	if Format == "TypedTypeScript" {
		return super::Model::Category::GeneratedTypeScript;
	}

	if Path.ends_with(".redb") {
		return super::Model::Category::Database;
	}

	super::Model::Category::Manifest
}

fn Collect_Generated(
	Root: &Path,

	Map: &super::super::Model::Map,

	Seeds: &mut BBTreeMap<
		(super::Model::Category, String),
		super::Model::Entry,
	>,
) {
	let Bundle_Prefixes: Vec<&str> =
		crate::Validate::Check::Bundle_DCE::Default_Directories
			.iter()
			.copied()
			.collect();

	let Shared = Hosted::Cache::Shared::Root(Root);

	let Shared_Relative = Hosted::Path::Relative_Or::Fn(Root, &Shared);

	let Store = Common::Profile::Layout::Build::StoreFile::Const;

	for Row in &Map.Artifacts {
		if !Row.Exists || Row.Kind == "Missing" || Row.Kind == "Directory" {
			continue;
		}

		if Row.Kind == "RuntimeStore"
			|| Common::Profile::Layout::Build::StoreFile::Has_Selector(&Row.Path)
			|| Row.Path.as_str() == Store
		{
			continue;
		}

		if Bundle_Prefixes.iter().any(|Prefix| {
			Row.Path.as_str() == *Prefix
				|| Row.Path.starts_with(&format!("{Prefix}/"))
		}) {
			continue;
		}

		if !Shared_Relative.is_empty()
			&& (Row.Path.as_str() == Shared_Relative
				|| Row.Path.starts_with(&format!("{Shared_Relative}/")))
		{
			continue;
		}

		let Category = Category_Of(&Row.Format, &Row.Path);

		let Some(Bytes) = File_Bytes(Root, &Row.Path) else {
			continue;
		};

		let ID = if Category == super::Model::Category::Database {
			Row.Path.clone()
		} else if Row.Producer.is_empty() {
			String::from("Unowned")
		} else {
			Row.Producer.clone()
		};

		Add_Entry(
			Seeds,
			Category,
			ID,
			Row.Owner.clone(),
			Row.Producer.clone(),
			Bytes,
			1,
		);
	}
}

fn Collect_Manifests(
	Root: &Path,

	Seeds: &mut BBTreeMap<
		(super::Model::Category, String),
		super::Model::Entry,
	>,
) -> Result<(), String> {
	let Topology = ::WorkspaceTopology::Collect::Build(Root)
		.map_err(|Why| format!("size manifests: {Why}"))?;

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	Add_Manifest(
		Root,
		::WorkspaceTopology::Contract::Cargo_Manifest_Relative,
		Seeds,
		&mut Seen,
	);

	for Package in &Topology.Packages {
		Add_Manifest(Root, &Package.Manifest, Seeds, &mut Seen);
	}

	for Crate in &Topology.Crates {
		Add_Manifest(Root, &Crate.Manifest, Seeds, &mut Seen);
	}

	for Row in &Topology.Tsconfig_Paths {
		Add_Manifest(Root, &Row.File, Seeds, &mut Seen);
	}

	for Row in &Topology.Source_Aliases {
		Add_Manifest(Root, &Row.File, Seeds, &mut Seen);
	}

	Ok(())
}

fn Add_Manifest(
	Root: &Path,

	Relative: &str,

	Seeds: &mut BBTreeMap<
		(super::Model::Category, String),
		super::Model::Entry,
	>,

	Seen: &mut BBTreeSet<String>,
) {
	if !Seen.insert(Relative.to_string()) {
		return;
	}

	let Some(Bytes) = File_Bytes(Root, Relative) else {
		return;
	};

	Add_Entry(
		Seeds,
		super::Model::Category::Manifest,
		Relative.to_string(),
		super::super::Contract::Host(Relative),
		String::from("WorkspaceTopology"),
		Bytes,
		1,
	);
}

fn Collect_Bundles(
	Root: &Path,

	Seeds: &mut BBTreeMap<
		(super::Model::Category, String),
		super::Model::Entry,
	>,
) {
	for &Relative in crate::Validate::Check::Bundle_DCE::Default_Directories {
		let At = Root.join(Relative);

		if !At.is_dir() {
			continue;
		}

		let Ok(Bytes) = crate::Build::Driver::CLI::Size::Dir_Bytes::Fn(&At)
		else {
			continue;
		};

		if Bytes == 0 {
			continue;
		}

		Add_Entry(
			Seeds,
			super::Model::Category::Bundle,
			Relative.to_string(),
			super::super::Contract::Host(Relative),
			String::from("Validate::Check::Bundle_DCE"),
			Bytes,
			0,
		);
	}
}

fn Collect_Packages(
	Root: &Path,

	Seeds: &mut BBTreeMap<
		(super::Model::Category, String),
		super::Model::Entry,
	>,
) {
	let Parts = crate::Build::Driver::CLI::Size::Size::Parts(Root);

	for (Name, At) in &Parts {
		if Parts.iter().any(|(Other_Name, Other_At)| {
			Other_Name != Name && At != Other_At && At.starts_with(Other_At)
		}) {
			continue;
		}

		let Ok(Bytes) = crate::Build::Driver::CLI::Size::Dir_Bytes::Fn(At)
		else {
			continue;
		};

		if Bytes == 0 {
			continue;
		}

		Add_Entry(
			Seeds,
			super::Model::Category::Package,
			Name.to_string(),
			String::from("Maintain"),
			String::from("Build::Driver::CLI::Size"),
			Bytes,
			0,
		);
	}
}

fn Collect_Databases(
	Root: &Path,

	Seeds: &mut BBTreeMap<
		(super::Model::Category, String),
		super::Model::Entry,
	>,
) {
	let Store = Common::Profile::Layout::Build::StoreFile::Const;

	if let Some(Bytes) = File_Bytes(Root, Store) {
		Add_Entry(
			Seeds,
			super::Model::Category::Database,
			Store.to_string(),
			String::from("Runtime"),
			String::from("Store"),
			Bytes,
			1,
		);
	}

	let Shared = Hosted::Cache::Shared::Root(Root);

	for Path in Hosted::Walk::Entries::Fn(&Shared) {
		let Meta = match std::fs::metadata(&Path) {
			Ok(Meta) => Meta,

			Err(_) => continue,
		};

		let Category = if Meta.is_dir() {
			if Contains_Redb(&Path) {
				super::Model::Category::Database
			} else {
				super::Model::Category::Cache
			}
		} else if Path.extension().and_then(|Each| Each.to_str())
			== Some("redb")
		{
			super::Model::Category::Database
		} else {
			super::Model::Category::Cache
		};

		let Ok(Bytes) = crate::Build::Driver::CLI::Size::Dir_Bytes::Fn(&Path)
		else {
			continue;
		};

		if Bytes == 0 {
			continue;
		}

		let Relative = Hosted::Path::Relative_Or::Fn(&Shared, &Path);

		let ID = format!("SharedCache/{Relative}");

		Add_Entry(
			Seeds,
			Category,
			ID,
			super::super::Contract::Host(&Relative),
			String::from("Hosted::Cache::Shared"),
			Bytes,
			0,
		);
	}
}

fn Contains_Redb(Directory: &Path) -> bool {
	let Options = ::ValidateModel::Repository::Walk_Options {
		Extensions: Some(&[".redb"]),

		Ignore_Directories: Hosted::Scan::Policies::Policy::Minimal.Skip_Directories(),

		Ignore_File: None,

		Max_Bytes: None,
	};

	!::ValidateModel::Repository::Walk(Directory, &Options).is_empty()
}

fn File_Bytes(Root: &Path, Relative: &str) -> Option<u64> {
	let Meta = std::fs::metadata(Root.join(Relative)).ok()?;

	if Meta.is_file() { Some(Meta.len()) } else { None }
}

fn Add_Entry(
	Seeds: &mut BBTreeMap<
		(super::Model::Category, String),
		super::Model::Entry,
	>,

	Category: super::Model::Category,

	ID: String,

	Owner: String,

	Producer: String,

	Bytes: u64,

	Files: usize,
) {
	if Bytes == 0 && Files == 0 {
		return;
	}

	let Key = (Category, ID.clone());

	let Entry = Seeds.entry(Key).or_insert_with(|| {
		super::Model::Entry {
			Category,

			ID: ID.clone(),

			Owner: Owner.clone(),

			Producer: Producer.clone(),

			Bytes: 0,

			Files: 0,

			Evaluation: None,

			Explained: false,

			Detail: String::new(),
		}
	});

	Entry.Bytes = Entry.Bytes.saturating_add(Bytes);

	Entry.Files = Entry.Files.saturating_add(Files);

	if Entry.Owner.is_empty() {
		Entry.Owner = Owner;
	}

	if Entry.Producer.is_empty() {
		Entry.Producer = Producer;
	}
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
