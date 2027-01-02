//! # Ownership::Manifest: content-addressed generated-artifact manifest and duplicate-content detection
//!
//! ## Contract
//!
//! - `Entry`: one content-addressed manifest row: the SHA-256 `Digest` of the
//!   bytes, their `Bytes` length and the sorted Land-relative `Paths` of every
//!   checked-in generated artifact that holds exactly those bytes.
//! - `Manifest`: the typed `Land.ArtifactManifest/1` projection (`Schema` plus
//!   `Entries` sorted by digest); `Digest_Of(<Path>)` looks one artifact path
//!   up and `Paths_Of(<Digest>)` returns every path with that content.
//! - `Build(<Root>, <Map>) -> Manifest`: hash every existing `File` artifact
//!   row of the ownership map that lives under a generated root (`/Generated/`
//!   or `.config/land/generated/`), reusing the canonical
//!   `SourceInventory::File_Facts::Digest` file engine (the same
//!   `Hosted::Scan::File::Digest` SourceInventory uses) and the ownership map
//!   rows; non-generated files, build-only staging copies under
//!   `Target/`, directories, missing or unreadable artifacts are not hashed.
//! - `Duplicates(&Manifest) -> Vec<Entry>`: every content-addressed entry whose
//!   `Paths` holds more than one checked-in artifact: two owners emitting
//!   identical bytes are a mirror, not a second artifact.
//! - `Findings(<Root>, <Map>) -> Vec<Model::Finding>`: one
//!   `DuplicateArtifactContent` finding per path of every duplicate group,
//!   naming the producer of that path and every other path holding the same
//!   bytes.
//! - `MUST` reuse `Hosted::Digest`, the ownership map and the ledger rows; no
//!   second hash, artifact table or JSON manifest lives here, and nothing is
//!   written.
//!
//! ## Limits
//!
//! - File artifacts under generated roots only:
//!   `Target/Knowledge.redb#<Section>` rows are hashed by
//!   `Provenance::Manifest`, and build-only evidence copies under `Target/`
//!   (for example the Knowledge Plan `IPCStat.ts` staging copy beside its
//!   checked-in Wind projection) are intentional staging mirrors, not duplicate
//!   checked-in artifacts.
//! - Raw bytes are compared without normalisation; line endings and generated
//!   banners are part of the content digest.

/// One content-addressed row of the generated-artifact manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
	/// SHA-256 of the artifact bytes (`Hosted::Digest::File`).
	pub Digest: String,

	/// Byte length of the content.
	pub Bytes: u64,

	/// Sorted Land-relative paths holding exactly this content.
	pub Paths: Vec<String>,
}

/// The typed content-addressed artifact manifest (`Land.ArtifactManifest/1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
	/// Manifest schema tag (`Contract::Manifest_Schema`).
	pub Schema: String,

	/// Content-addressed rows sorted by digest.
	pub Entries: Vec<Entry>,
}

impl Manifest {
	/// Number of distinct content digests in the manifest.
	pub fn Len(&self) -> usize { self.Entries.len() }

	/// Whether the manifest holds no artifacts.
	pub fn Is_Empty(&self) -> bool { self.Entries.is_empty() }

	/// The content digest of one artifact path, when it is in the manifest.
	pub fn Digest_Of(&self, Path: &str) -> Option<&str> {
		self.Entries
			.iter()
			.find(|Each| Each.Paths.iter().any(|One| One == Path))
			.map(|Each| Each.Digest.as_str())
	}

	/// Every artifact path holding one content digest.
	pub fn Paths_Of(&self, Digest: &str) -> Option<&[String]> {
		self.Entries
			.iter()
			.find(|Each| Each.Digest == Digest)
			.map(|Each| Each.Paths.as_slice())
	}

	/// Entries whose content is shared by more than one checked-in artifact.
	pub fn Duplicates(&self) -> Vec<Entry> {
		self.Entries
			.iter()
			.filter(|Each| Each.Paths.len() > 1)
			.cloned()
			.collect()
	}
}

/// Whether one artifact path lives under a generated root.
fn Is_Generated(Path: &str) -> bool {
	Path.starts_with(".config/land/generated/") || Path.contains("/Generated/")
}

/// Build the content-addressed manifest of checked-in generated artifacts.
pub fn Build(Root: &Path, Map: &super::Model::Map) -> Manifest {
	let mut By_Digest: BBTreeMap<String, Entry> = BBTreeMap::new();

	for Row in &Map.Artifacts {
		if !Row.Exists || Row.Kind != "File" || !Is_Generated(&Row.Path) {
			continue;
		}

		if Row.Path.starts_with("Target/") {
			continue;
		}

		let Ok((Digest, Bytes)) =
			crate::Derivation::SourceInventory::File_Facts::Digest(Root, &Row.Path)
		else {
			continue;
		};

		match By_Digest.get_mut(&Digest) {
			Some(Existing) => Existing.Paths.push(Row.Path.clone()),

			None => {
				By_Digest.insert(
					Digest.clone(),
					Entry { Digest, Bytes, Paths: vec![Row.Path.clone()] },
				);
			},
		}
	}

	let mut Entries: Vec<Entry> =
		By_Digest.iter().map(|(_, Each)| Each.clone()).collect();

	for Each in &mut Entries {
		Each.Paths.sort();
	}

	Entries.sort_by(|Left, Right| Left.Digest.cmp(&Right.Digest));

	Manifest { Schema: String::from(super::Contract::Manifest_Schema), Entries }
}

/// One duplicate-content finding per path of every duplicate group.
pub fn Findings(
	Root: &Path,

	Map: &super::Model::Map,
) -> Vec<super::Model::Finding> {
	let Manifest = Build(Root, Map);

	let mut Out: Vec<super::Model::Finding> = Vec::new();

	for Entry in Manifest.Duplicates() {
		for Path in &Entry.Paths {
			let Producer = Map
				.Artifacts
				.iter()
				.find(|Each| Each.Path == *Path)
				.map(|Each| Each.Producer.clone())
				.unwrap_or_default();

			let Others: Vec<&str> = Entry
				.Paths
				.iter()
				.filter(|Each| *Each != Path)
				.map(String::as_str)
				.collect();

			Out.push(super::Model::Finding {
				Kind:super::Contract::Finding_Duplicate_Content.to_string(),

				Path:Path.clone(),

				Producer,

				Consumer:String::new(),

				Detail:format!(
					"generated artifact content is byte-identical to {} (SHA-256 {}, {} bytes); keep one owner and delete the mirror",

					Others.join(", "),

					Entry.Digest,

					Entry.Bytes
				),
			});
		}
	}

	Out
}

#[cfg(test)]
mod Test {
	use super::{Build, Findings};

	struct Fixture {
		Root: std::path::PathBuf,
	}

	impl Fixture {
		fn New(Name: &str) -> Self {
			let Root = std::env::temp_dir()
				.join(format!("land-manifest-{}-{Name}", std::process::id()));

			let _ = std::fs::remove_dir_all(&Root);

			std::fs::create_dir_all(&Root).unwrap();

			Fixture { Root }
		}

		fn Write(&self, Relative: &str, Text: &str) {
			let At = self.Root.join(Relative);

			if let Some(Parent) = At.parent() {
				std::fs::create_dir_all(Parent).unwrap();
			}

			std::fs::write(At, Text).unwrap();
		}
	}

	impl Drop for Fixture {
		fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
	}

	fn Artifact(Path: &str, Producer: &str) -> super::super::Model::Artifact {
		super::super::Model::Artifact {
			Path: Path.to_string(),

			Kind: String::from("File"),

			Owner: String::from("Maintain"),

			Crate: String::from("LibraryMaintain"),

			Host: String::from("Maintain"),

			Producer: Producer.to_string(),

			Consumers: Vec::new(),

			Storage: String::from("CheckedIn"),

			Format: String::from("TypedTypeScript"),

			Freshness: String::from("none"),

			Certificate: String::new(),

			Gate: String::from("Test"),

			Declared: true,

			Exists: true,
		}
	}

	fn Map(Paths: &[(&str, &str)]) -> super::super::Model::Map {
		super::super::Model::Map {
			Schema: String::from("Land.Ownership/1"),

			Generator: String::from("Maintain Test"),

			Producers: Vec::new(),

			Artifacts: Paths
				.iter()
				.map(|(Path, Producer)| Artifact(*Path, *Producer))
				.collect(),

			Findings: Vec::new(),
		}
	}

	#[test]
	fn Build_Groups_Identical_Generated_Files_And_Skips_Non_Generated() {
		let Fixture = Fixture::New("groups");

		Fixture.Write("Element/Sky/Source/Generated/Alpha.ts", "same\n");

		Fixture.Write("Element/Wind/Source/Generated/Beta.ts", "same\n");

		Fixture.Write("Element/Sky/Source/Generated/Gamma.ts", "other\n");

		Fixture.Write("Element/Sky/capabilities/default.json", "same\n");

		Fixture.Write("Target/Knowledge/Plan/Alpha.ts", "same\n");

		let Map = Map(&[
			("Element/Sky/Source/Generated/Alpha.ts", "Maintain.Test.A"),
			("Element/Wind/Source/Generated/Beta.ts", "Maintain.Test.B"),
			("Element/Sky/Source/Generated/Gamma.ts", "Maintain.Test.C"),
			("Element/Sky/capabilities/default.json", "Maintain.Test.D"),
			("Target/Knowledge/Plan/Alpha.ts", "Maintain.Test.A"),
		]);

		let Manifest = Build(&Fixture.Root, &Map);

		assert_eq!(Manifest.Len(), 2);

		let Duplicates = Manifest.Duplicates();

		assert_eq!(Duplicates.len(), 1);

		assert_eq!(Duplicates[0].Paths.len(), 2);

		assert_eq!(
			Duplicates[0].Paths,
			vec![
				String::from("Element/Sky/Source/Generated/Alpha.ts"),
				String::from("Element/Wind/Source/Generated/Beta.ts"),
			]
		);

		let Digest = Manifest
			.Digest_Of("Element/Sky/Source/Generated/Alpha.ts")
			.expect("alpha digest");

		assert_eq!(Manifest.Paths_Of(Digest).unwrap().len(), 2);

		assert!(
			Manifest
				.Digest_Of("Element/Sky/capabilities/default.json")
				.is_none()
		);

		assert!(Manifest.Digest_Of("Target/Knowledge/Plan/Alpha.ts").is_none());
	}

	#[test]
	fn Different_Content_Never_Groups() {
		let Fixture = Fixture::New("distinct");

		Fixture.Write("Element/Sky/Source/Generated/Alpha.ts", "one\n");

		Fixture.Write("Element/Sky/Source/Generated/Beta.ts", "two\n");

		let Map = Map(&[
			("Element/Sky/Source/Generated/Alpha.ts", "Maintain.Test.A"),
			("Element/Sky/Source/Generated/Beta.ts", "Maintain.Test.B"),
		]);

		let Manifest = Build(&Fixture.Root, &Map);

		assert_eq!(Manifest.Len(), 2);

		assert!(Manifest.Duplicates().is_empty());

		assert!(Findings(&Fixture.Root, &Map).is_empty());
	}

	#[test]
	fn Findings_Report_Each_Duplicate_Path_With_Producer() {
		let Fixture = Fixture::New("findings");

		Fixture.Write("Element/Sky/Source/Generated/Alpha.ts", "same\n");

		Fixture.Write("Element/Wind/Source/Generated/Beta.ts", "same\n");

		let Map = Map(&[
			("Element/Sky/Source/Generated/Alpha.ts", "Maintain.Test.A"),
			("Element/Wind/Source/Generated/Beta.ts", "Maintain.Test.B"),
		]);

		let Found = Findings(&Fixture.Root, &Map);

		assert_eq!(Found.len(), 2);

		assert!(Found.iter().all(|Each| {
			Each.Kind == super::super::Contract::Finding_Duplicate_Content
		}));

		assert!(Found.iter().any(|Each| {
			Each.Path == "Element/Sky/Source/Generated/Alpha.ts"
				&& Each.Producer == "Maintain.Test.A"
				&& Each.Detail.contains("Element/Wind/Source/Generated/Beta.ts")
		}));

		assert!(Found.iter().any(|Each| {
			Each.Path == "Element/Wind/Source/Generated/Beta.ts"
				&& Each.Producer == "Maintain.Test.B"
		}));
	}

	#[test]
	fn Audit_Appends_Duplicate_Content_Finding() {
		let Fixture = Fixture::New("audit");

		Fixture.Write("Element/Sky/Source/Generated/Alpha.ts", "same\n");

		Fixture.Write("Element/Wind/Source/Generated/Beta.ts", "same\n");

		let mut Map = Map(&[
			("Element/Sky/Source/Generated/Alpha.ts", "Maintain.Test.A"),
			("Element/Wind/Source/Generated/Beta.ts", "Maintain.Test.B"),
		]);

		super::super::Check::Audit(&Fixture.Root, &mut Map);

		assert!(Map.Findings.iter().any(|Each| {
			Each.Kind == super::super::Contract::Finding_Duplicate_Content
		}));
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
