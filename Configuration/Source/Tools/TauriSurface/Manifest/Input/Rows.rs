//! # Tools::TauriSurface::Manifest::Input::Rows: the declared direct input rows of the Tauri surface certificate: one `File` row per declared input file and one `Directory` row per declared input tree, digested by `Provenance::Digest::Directory`. Missing optional inputs are skipped; duplicate declarations keep their first position.
//!
//! ## Contract
//!
//! - `Fn`: The declared direct input rows of the Tauri surface certificate: one `File` row per declared input file and one `Directory` row per declared input tree, digested by `Provenance::Digest::Directory`. Missing optional inputs are skipped; duplicate declarations keep their first position.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// The declared direct input rows of the Tauri surface certificate: one
/// `File` row per declared input file and one `Directory` row per declared
/// input tree, digested by `Provenance::Digest::Directory`. Missing optional
/// inputs are skipped; duplicate declarations keep their first position.
///
/// # Errors
///
/// Returns a message when the descriptor cannot be read or parsed.
pub fn Fn(
	Root: &std::path::Path,
) -> Result<Vec<Hosted::Certificate::DigestRow>, String> {
	Hosted::Scan::Cache::Bind(Root);

	let mut Rows: Vec<Hosted::Certificate::DigestRow> = Vec::new();

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	for Relative in Input_Roots(Root)? {
		if !Seen.insert(Relative.clone()) {
			continue;
		}

		if Relative == TAURI_CONFIG_FACT {
			if let Ok((SHA, Bytes)) = Tauri_Config_Section_Digest(Root) {
				Rows.push(Hosted::Certificate::DigestRow {
					Path: String::from(TAURI_CONFIG_FACT_SECTION),
					Kind: String::from("Section"),
					SHA256: SHA,
					Bytes,
					Policy: String::new(),
				});
			}

			continue;
		}

		let At = Root.join(&Relative);

		if At.is_file() {
			if let Ok(Row) =
				Hosted::Certificate::DigestRow::From_File(Root, &Relative)
			{
				Rows.push(Row);
			}
		} else if At.is_dir() {
			if let Ok((SHA, Bytes)) =
				::Generator::Provenance::Digest::Directory(&At)
			{
				Rows.push(Hosted::Certificate::DigestRow {
					Path: Relative,
					Kind: String::from("Directory"),
					SHA256: SHA,
					Bytes,
					Policy: String::new(),
				});
			}
		}
	}

	Ok(Rows)
}

use bbtree::unsync::BBTreeSet;

use crate::Tools::TauriSurface::Constant::Fact::TauriConfigFact::Const as TAURI_CONFIG_FACT;
use crate::Tools::TauriSurface::Constant::Fact::TauriConfigFactSection::Const as TAURI_CONFIG_FACT_SECTION;
use crate::Tools::TauriSurface::Manifest::Input::Roots::Fn as Input_Roots;
use crate::Tools::TauriSurface::Manifest::Input::Section::Fn as Tauri_Config_Section_Digest;
