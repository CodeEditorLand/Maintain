//! # Build::Driver::Export::Bundle::Distribution_Configured: Whether the configuration asks for any distribution behaviour.

/// Whether the configuration asks for any distribution behaviour.
pub(crate) fn Fn(Context:&Context) -> bool {

	let Some(Binary) = &Context.Config.Binary else {
		return false;
	};

	Binary.Sign.as_ref().is_some_and(|Each| {
		Each.MacOS.as_ref().is_some_and(|Each| NonEmpty(&Each.Identity))

			|| Each.Windows.as_ref().is_some_and(|Each| {
				NonEmpty(&Each.Certificate) || NonEmpty(&Each.Thumbprint)
			})

			|| Each.Linux.as_ref().is_some_and(|Each| NonEmpty(&Each.GPGKey))
	}) || Binary
		.Notarize
		.as_ref()
		.and_then(|Each| Each.MacOS.as_ref())
		.is_some_and(|Each| {
			NonEmpty(&Each.AppleID)

				|| NonEmpty(&Each.TeamID)

				|| NonEmpty(&Each.KeyPath)

				|| NonEmpty(&Each.KeyID)

				|| NonEmpty(&Each.Issuer)
		})

		|| Binary.Updater.as_ref().is_some_and(|Each| {
			Each.Enabled == Some(true) && NonEmpty(&Each.Pubkey)
		})
}

use crate::Build::Driver::{
	Export::{
		Bundle::{
			NonEmpty::Fn as NonEmpty,
		},
		Contract::Context::ContractContextRowType as Context,
		Hook::{
			Build::Fn as Build,
		},
	},
};

use self::Fn as Distribution_Configured;
