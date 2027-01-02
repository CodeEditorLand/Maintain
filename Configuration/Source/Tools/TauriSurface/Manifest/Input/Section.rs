//! # Tools::TauriSurface::Manifest::Input::Section: canonical digest and byte length of the typed `Upstream.TauriConfig` fact rows, shared by the certificate input row and the derivation fingerprint so unrelated store writes never stale the Tauri surface certificate.
//!
//! ## Contract
//!
//! - `Fn`: Canonical digest and byte length of the typed `Upstream.TauriConfig`
//!   fact rows, shared by the certificate input row and the derivation
//!   fingerprint so unrelated store writes never stale the Tauri surface
//!   certificate.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Canonical digest and byte length of the typed `Upstream.TauriConfig` fact
/// rows, shared by the certificate input row and the derivation fingerprint so
/// unrelated store writes never stale the Tauri surface certificate.
pub fn Fn(Root: &std::path::Path) -> Result<(String, u64), String> {
	let Store = Root.join(TAURI_CONFIG_FACT);

	let Fact = Store::Upstream::TauriConfig::Read(&Store)
		.map_err(|Why| format!("tauri config fact section: {Why}"))?;

	let Bytes = serde_json::to_vec(&Fact)
		.map_err(|Why| format!("tauri config fact section: {Why}"))?;

	Ok((Hosted::Digest::Bytes::Fn(&Bytes), Bytes.len() as u64))
}

use crate::Tools::TauriSurface::Constant::Fact::TauriConfigFact::Const as TAURI_CONFIG_FACT;
