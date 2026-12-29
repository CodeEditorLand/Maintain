//! # Script::Release::Updater::Decode::Verify_Signature: Verify that one updater `.sig` is a minisign signature box made by the

/// Verify that one updater `.sig` is a minisign signature box made by the
/// configured `pubkey` (key id and algorithm agree). This is a structural
/// pre-publish check, not the Ed25519 verification Tauri performs at install
/// time.
pub(crate) fn Fn(Artefact:&Path, Signature:&str, Pubkey:&str) -> Type<()> {
	let PublicKey =
		crate::Script::Release::Updater::Decode::Decode_Base64::Fn(Pubkey)
			.ok_or_else(|| {
				Enum::Refused(format!(
					"binary.updater.pubkey is not valid base64; cannot verify {}",
					Artefact.display()
				))
			})?;

	let (_, PublicKeyID) =
		crate::Script::Release::Updater::Decode::Minisign_Key_ID::Fn(
			&PublicKey,
		)
		.ok_or_else(|| {
			Enum::Refused(format!(
				"binary.updater.pubkey is not a minisign public key; cannot \
			 verify {}",
				Artefact.display()
			))
		})?;

	let SignatureBytes =
		crate::Script::Release::Updater::Decode::Decode_Base64::Fn(Signature)
			.ok_or_else(|| {
			Enum::Refused(format!(
				"{} has a .sig that is not valid base64",
				Artefact.display()
			))
		})?;

	let (_, SignatureID) =
		crate::Script::Release::Updater::Decode::Minisign_Key_ID::Fn(
			&SignatureBytes,
		)
		.ok_or_else(|| {
			Enum::Refused(format!(
				"{} has a .sig that is not a minisign signature box",
				Artefact.display()
			))
		})?;

	if SignatureID != PublicKeyID {
		return Err(Enum::Refused(format!(
			"{} has a .sig made by a different key than binary.updater.pubkey",
			Artefact.display()
		)));
	}

	Ok(())
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Command;
