//! # Tools::TauriSurface::Manifest::Input::Roots: the declared direct input roots of the Tauri surface derivation, in order: the descriptor, the Tauri config profiles, the MIME table, the Rest Tauri config fact, the Mountain source tree and every descriptor command/webview source.
//!
//! ## Contract
//!
//! - `Fn`: The declared direct input roots of the Tauri surface derivation, in order: the descriptor, the Tauri config profiles, the MIME table, the Rest Tauri config fact, the Mountain source tree and every descriptor command/webview source.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// The declared direct input roots of the Tauri surface derivation, in order:
/// the descriptor, the Tauri config profiles, the MIME table, the Rest Tauri
/// config fact, the Mountain source tree and every descriptor command/webview
/// source.
///
/// # Errors
///
/// Returns a message when the descriptor cannot be read or parsed.
pub(in crate::Tools::TauriSurface) fn Fn(Root: &std::path::Path) -> Result<Vec<String>, String> {
	let Descriptor = ReadDescriptor(Root)?;

	let MIMERelative = Descriptor
		.MIME_Table
		.clone()
		.unwrap_or_else(|| DEFAULT_MIME_TABLE.to_string());

	let mut Roots: Vec<String> = vec![
		DESCRIPTOR.to_string(),
		TAURI_CONFIG_BASE.to_string(),
		TAURI_CONFIG_PROD.to_string(),
		TAURI_CONFIG_STORE.to_string(),
		DEFAULT_MIME_TABLE.to_string(),
		TAURI_CONFIG_FACT.to_string(),
		MOUNTAIN_SOURCE.to_string(),
		MIMERelative,
	];

	for ProfileInput in PROFILE_INPUT_ROOTS {
		Roots.push((*ProfileInput).to_string());
	}

	for Source in Descriptor
		.Command_Sources
		.iter()
		.chain(Descriptor.Webview_Sources.iter())
	{
		Roots.push(Source.clone());
	}

	Ok(Roots)
}

use crate::Tools::TauriSurface::Constant::Fact::TauriConfigFact::Const as TAURI_CONFIG_FACT;
use crate::Tools::TauriSurface::Constant::Source::DefaultMimeTable::Const as DEFAULT_MIME_TABLE;
use crate::Tools::TauriSurface::Constant::Source::Descriptor::Const as DESCRIPTOR;
use crate::Tools::TauriSurface::Constant::Source::MountainSource::Const as MOUNTAIN_SOURCE;
use crate::Tools::TauriSurface::Constant::Source::ProfileInputRoots::Const as PROFILE_INPUT_ROOTS;
use crate::Tools::TauriSurface::Constant::Source::TauriConfigBase::Const as TAURI_CONFIG_BASE;
use crate::Tools::TauriSurface::Constant::Source::TauriConfigProd::Const as TAURI_CONFIG_PROD;
use crate::Tools::TauriSurface::Constant::Source::TauriConfigStore::Const as TAURI_CONFIG_STORE;
use crate::Tools::TauriSurface::Descriptor::Read::Fn as ReadDescriptor;
