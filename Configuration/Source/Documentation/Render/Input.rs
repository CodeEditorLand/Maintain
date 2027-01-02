//! # Documentation::Render::Input: the content digest of one Element tree's inputs
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Target) -> ErrorResultType<String>`: deterministic SHA-256
//!   over the Element's own files (excluding its top-level generated
//!   `Documentation` tree, tests, and build/cache directories), plus the
//!   workspace `Cargo.toml`, `Cargo.lock`, `.cargo/config.toml` and
//!   `rust-toolchain.toml` when present, folded through
//!   `Hosted::Digest::Certificate_Rows`.
//! - `MUST` use the shared digest, walk and certificate-row owners so row paths
//!   and digests are canonical and independent of traversal order.
//!
//! ## Limits
//!
//! - Dependency crate source changes outside the Element are not folded into
//!   this tree's input digest; each Element owns its own tree.
//! - Unreadable entries are skipped by the shared walk owner.

const SKIP_TOP: &[&str] = &[
	"Documentation",
	"Test",
	"tests",
	"Target",
	"target",
	"node_modules",
	".git",
	".github",
	"bin",
	"obj",
	"dist",
	"out",
];

const SKIP_NESTED: &[&str] =
	&["Target", "target", "node_modules", ".git", "bin", "obj", "dist", "out"];

/// The content digest of one Element tree's inputs.
pub fn Fn(
	LandRoot: &Path,
	Target: &DocumentationScope,
) -> ErrorResultType<String> {
	let mut Rows: Vec<Hosted::Certificate::DigestRow> = Vec::new();

	for Relative in [
		"Cargo.toml",
		"Cargo.lock",
		".cargo/config.toml",
		"rust-toolchain.toml",
	] {
		let At = LandRoot.join(Relative);

		if At.is_file() {
			let mut Row =
				Hosted::Certificate::DigestRow::From_File(LandRoot, Relative)
					.map_err(|Why| {
					RuntimeErrorEnum::IO(std::io::Error::other(Why))
				})?;

			Row.Path = format!("workspace/{Relative}");

			Rows.push(Row);
		}
	}

	let mut Files: Vec<std::path::PathBuf> = Vec::new();

	for Entry in Hosted::Walk::Entries::Fn(&Target.Directory) {
		let Name = Entry
			.file_name()
			.and_then(|Each| Each.to_str())
			.unwrap_or_default()
			.to_string();

		if Entry.is_dir() {
			if SKIP_TOP.contains(&Name.as_str()) {
				continue;
			}

			Files.extend(Hosted::Walk::FilesAnySkipping::Fn(
				&Entry,
				&[],
				SKIP_NESTED,
			));
		} else if Entry.is_file() {
			Files.push(Entry);
		}
	}

	for File in Files {
		let Relative = File.strip_prefix(&Target.Directory).map_err(|Why| {
			RuntimeErrorEnum::Refused(format!(
				"documentation: {}: {}",
				File.display(),
				Why
			))
		})?;

		let Parts: Vec<String> = Relative
			.components()
			.map(|Each| Each.as_os_str().to_string_lossy().into_owned())
			.collect();

		let Relative = Parts.join("/");

		let Row = Hosted::Certificate::DigestRow::From_File(
			&Target.Directory,
			&Relative,
		)
		.map_err(|Why| RuntimeErrorEnum::IO(std::io::Error::other(Why)))?;

		Rows.push(Row);
	}

	Ok(Hosted::Digest::Certificate_Rows::Fn(&Rows))
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::DocumentationCore::Scope::DocumentationScope;
