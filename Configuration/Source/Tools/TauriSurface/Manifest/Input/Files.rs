//! # Tools::TauriSurface::Manifest::Input::Files: every direct source file the Tauri surface derivation reads, as sorted repository-relative forward-slashed paths.
//!
//! ## Contract
//!
//! - `Fn`: Every direct source file the Tauri surface derivation reads, as sorted repository-relative forward-slashed paths.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Every direct source file the Tauri surface derivation reads, as sorted
/// repository-relative forward-slashed paths.
///
/// The list is the one fingerprint source: the descriptor, the Tauri config
/// profiles, the MIME table, the Rest Tauri config fact, the Mountain source
/// tree and every descriptor command/webview source. Missing optional files
/// are skipped; directories are walked recursively in sorted order.
///
/// # Errors
///
/// Returns a message when the descriptor cannot be read or parsed.
pub fn Fn(
	Root: &std::path::Path,
) -> Result<Vec<String>, String> {
	let Roots: Vec<std::path::PathBuf> = Input_Roots(Root)?
		.into_iter()
		.filter(|Relative| Relative != TAURI_CONFIG_FACT)
		.map(|Relative| Root.join(Relative))
		.collect();

	// Bounded parallel directory walk (symlinks followed, exactly like the
	// previous recursive `is_dir`/`is_file` classification); the returned
	// list is sorted and de-duplicated below, so worker scheduling never
	// affects the file set or its order.
	let Walked = Hosted::Derivation::Incremental::Walk_Files(
		&Roots,
		true,
		Hosted::Derivation::Incremental::Workers(),
	);

	let mut Files: Vec<String> = Walked
		.into_iter()
		.filter_map(|At| Hosted::Path::Relative::Fn(Root, &At))
		.collect();

	Files.sort();

	Files.dedup();

	Ok(Files)
}

use crate::Tools::TauriSurface::Constant::Fact::TauriConfigFact::Const as TAURI_CONFIG_FACT;
use crate::Tools::TauriSurface::Manifest::Input::Roots::Fn as Input_Roots;
