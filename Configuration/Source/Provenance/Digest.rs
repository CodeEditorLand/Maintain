//! # Provenance::Digest: deterministic SHA-256 of files, trees, globs and declared rows
//!
//! ## Contract
//!
//! - `File(Path) -> (SHA256, Bytes)`: SHA-256 of the raw file bytes.
//! - `Directory(Dir) -> (SHA256, Bytes)`: SHA-256 over the sorted
//!   `<relative-path> NUL <file-sha256> LF` rows of every file below `Dir`;
//!   `Bytes` is the total file-byte count.
//! - `Glob(Root, Pattern) -> (SHA256, Bytes)`: the same canonical rows over
//!   every file matching `Pattern`, relative to `Root`; empty when nothing
//!   matches.
//! - `Input(Root, Declared)` / `Output(Root, Declared)`: classify and digest
//!   one ledger input/output. Inputs are `File`, `Directory`, `Glob`, `Missing`
//!   or `Symbolic`; outputs are `File`, `Directory`, `Section`, `Missing` and
//!   carry their `CheckedIn`/`BuildOnly` policy.
//! - `Clean(Declared)`: the canonical declared-input path: trimmed, with a
//!   trailing ` (annotation)` description removed. Both `Input` (which records
//!   the cleaned path in the manifest) and `Provenance::Check` (which compares
//!   declared inputs with recorded rows) use this one function so ledger
//!   annotations stay metadata and never become part of the input identity.
//! - `MUST NOT` invent a digest for a symbolic input.
//!
//! ## Limits
//!
//! - The tree/glob/file digest algorithms are owned by `Hosted::Digest::Tree`;
//!   this module only classifies ledger declarations and delegates. Walks
//!   regular files only: symbolic links are skipped, build/cache directories
//!   (`Target`, `target`, `node_modules`, `.git`, `bin`, `obj`, `dist`, `out`)
//!   are pruned, and rows are sorted by forward-slashed relative path.

use std::path::Path;

/// SHA-256 and byte length of one file.
pub fn File(Path:&Path) -> Result<(String, u64), String> {

	Hosted::Digest::Tree::File(Path)
}

/// Digest one directory tree.
pub fn Directory(Dir:&Path) -> Result<(String, u64), String> {

	Hosted::Digest::Tree::Directory(Dir)
}

/// Digest the files matched by one root-relative glob pattern.
pub fn Glob(Root:&Path, Pattern:&str) -> Result<(String, u64), String> {

	Hosted::Digest::Tree::Glob(Root, Pattern)
}

/// Freshness verification for one certificate with the owning generator's
/// digest convention applied to rows that are not canonical tree digests.
///
/// KnowledgeDCE's two `Glob` rows are composite JSON digests over selected
/// fact tables and profile files, not the canonical tree row stream; they are
/// resolved from the KnowledgeDCE ingest map so existing certificate bytes
/// and keys stay unchanged. Every other row and domain uses
/// `Hosted::Certificate::Fresh` directly.
pub fn Fresh_Certificate(
	Certificate:&Hosted::Derivation::Certificate,

	Root:&Path,
) -> Vec<Hosted::Certificate::Problem> {

	Hosted::Certificate::Fresh_With(
		Certificate,

		Root,

		Resolve_Certificate_Row(Certificate, Root),
	)
}

/// The owning generator's digest resolver for certificate rows that are not
/// canonical tree digests: KnowledgeDCE's `Glob` rows are composite JSON
/// digests resolved from the KnowledgeDCE ingest map; every other row returns
/// `None` so the canonical `Hosted::Digest::Tree` verifier handles it.
///
/// Shared by `Fresh_Certificate` and `Hosted::Derivation::Drift::
/// Verify_Certificate_With` so gates and the provenance manifest use one
/// resolver.
pub fn Resolve_Certificate_Row(
	Certificate:&Hosted::Derivation::Certificate,

	Root:&Path,
) -> impl Fn(
	&Hosted::Certificate::DigestRow,

	&Path,
) -> Option<Result<(String, u64), String>>
+ Sync
+ 'static {

	let Uses_Composite_Glob = Certificate.Domain
		== crate::KnowledgeDCE::Contract::Domain_ID
		&& Certificate.Inputs.iter().any(|Row| Row.Kind == "Glob");

	let Digests = match Uses_Composite_Glob {
		true => crate::KnowledgeDCE::Ingest::Digests_Only(Root).ok(),

		false => None,
	};

	move |Row, _| {
		if Row.Kind != "Glob" {
			return None;
		}

		let Digests = Digests.as_ref()?;

		Digests.get(&Row.Path).map(|SHA| Ok((SHA.clone(), 0)))
	}
}

fn Symbolic(Path:&str) -> super::Model::Digest_Row::Struct {

	super::Model::Digest_Row::Struct {
		Path:Path.to_string(),

		Kind:String::from("Symbolic"),

		SHA256:String::new(),

		Bytes:0,

		Policy:String::new(),
	}
}

fn Missing(Path:&str) -> super::Model::Digest_Row::Struct {

	super::Model::Digest_Row::Struct {
		Path:Path.to_string(),

		Kind:String::from("Missing"),

		SHA256:String::new(),

		Bytes:0,

		Policy:String::new(),
	}
}

fn Pathish(Text:&str) -> bool { Text.contains('/') || Text.contains('.') }

pub(super) fn Clean(Declared:&str) -> &str {

	let Trimmed = Declared.trim();

	match Trimmed.find(" (") {
		Some(At) => Trimmed[..At].trim(),

		None => Trimmed,
	}
}

/// Classify and digest one declared input.
pub fn Input(Root:&Path, Declared:&str) -> super::Model::Digest_Row::Struct {

	let Path = Clean(Declared);

	let Has_Glob = Path.contains('*') || Path.contains('?');

	if Path.is_empty()

		|| (!Pathish(Path) && !Has_Glob)

		|| (Path.contains(' ') && !Path.contains('/'))

	{
		return Symbolic(Path);
	}

	let Full = Root.join(Path);

	if Full.is_file() {
		if let Ok((SHA, Bytes)) = File(&Full) {
			return super::Model::Digest_Row::Struct {
				Path:Path.to_string(),

				Kind:String::from("File"),

				SHA256:SHA,

				Bytes,

				Policy:String::new(),
			};
		}
	}

	if Full.is_dir() {
		if let Ok((SHA, Bytes)) = Directory(&Full) {
			return super::Model::Digest_Row::Struct {
				Path:Path.to_string(),

				Kind:String::from("Directory"),

				SHA256:SHA,

				Bytes,

				Policy:String::new(),
			};
		}
	}

	if Has_Glob {
		if let Ok((SHA, Bytes)) = Glob(Root, Path) {
			return super::Model::Digest_Row::Struct {
				Path:Path.to_string(),

				Kind:String::from("Glob"),

				SHA256:SHA,

				Bytes,

				Policy:String::new(),
			};
		}
	}

	match Pathish(Path) {
		true => Missing(Path),

		false => Symbolic(Path),
	}
}

/// Classify and digest one declared output.
pub fn Output(Root:&Path, Declared:&str) -> super::Model::Digest_Row::Struct {

	let (Path, Section) = match Declared.split_once('#') {
		Some((Path, _)) => (Path, true),

		None => (Declared, false),
	};

	let Policy = match super::Contract::Is_Build_Only(Path) {
		true => "BuildOnly",

		false => "CheckedIn",
	};

	let Full = Root.join(Path);

	let (Kind, SHA, Bytes) = if Full.is_file() {
		match File(&Full) {
			Ok((SHA, Bytes)) => {
				let Kind = match Section {
					true => "Section",

					false => "File",
				};

				(Kind, SHA, Bytes)
			},

			Err(_) => ("Missing", String::new(), 0),
		}
	} else if Full.is_dir() {
		match Directory(&Full) {
			Ok((SHA, Bytes)) => ("Directory", SHA, Bytes),

			Err(_) => ("Missing", String::new(), 0),
		}
	} else {
		("Missing", String::new(), 0)
	};

	super::Model::Digest_Row::Struct {
		Path:Declared.to_string(),

		Kind:Kind.to_string(),

		SHA256:SHA,

		Bytes,

		Policy:Policy.to_string(),
	}
}
