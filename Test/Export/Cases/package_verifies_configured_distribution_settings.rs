//! # Test::Export::Cases::package_verifies_configured_distribution_settings: Assert `package` verifies each configured distribution setting and refuses the fixture bundle when the artefact cannot be verified, naming the setting.

/// Assert `package` verifies each configured distribution setting and refuses
/// the fixture bundle when the artefact cannot be verified, naming the setting.
#[test]
fn Fn() {

	let Empty = || {
		LibraryMaintain::Configuration::Binary::Struct {
			IdentifierTemplate:None,

			NameTemplate:None,

			Notarize:None,

			Sign:None,

			Updater:None,

			VersionFormat:None,
		}
	};

	assert!(
		PackageRefusal(LibraryMaintain::Configuration::Binary::Struct {
		Sign:Some(LibraryMaintain::Configuration::Binary::Sign::Struct {
			Linux:None,

			MacOS:Some(
				LibraryMaintain::Configuration::Binary::Sign::MacOS::Struct {
					Entitlements:None,

					GatekeeperAssess:None,

					HardenedRuntime:None,

					Identity:Some(String::from("Developer ID Application")),
				},
			),

			Windows:None,
		}),

		..Empty()
	}).contains("binary.sign.macos.identity is set")
	);

	assert!(
		PackageRefusal(LibraryMaintain::Configuration::Binary::Struct {
		Sign:Some(LibraryMaintain::Configuration::Binary::Sign::Struct {
			Linux:None,

			MacOS:None,

			Windows:Some(
				LibraryMaintain::Configuration::Binary::Sign::Windows::Struct {
					Certificate:Some(String::from("certificate.pfx")),

					TsaCanOnlyAccessURLs:None,

					Thumbprint:None,

					TimestampServer:None,
				},
			),
		}),

		..Empty()
	}).contains("binary.sign.windows is configured")
	);

	assert!(PackageRefusal(LibraryMaintain::Configuration::Binary::Struct {
		Sign:Some(LibraryMaintain::Configuration::Binary::Sign::Struct {
			Linux:Some(
				LibraryMaintain::Configuration::Binary::Sign::Linux::Struct {
					GPGKey:Some(String::from("key-id")),

					GPGPassphraseEnvironmentVariable:None,
				},
			),

			MacOS:None,

			Windows:None,
		}),

		..Empty()
	}).contains("binary.sign.linux.gpg_key is set"));

	assert!(
		PackageRefusal(LibraryMaintain::Configuration::Binary::Struct {
		Notarize:Some(
			LibraryMaintain::Configuration::Binary::Notarize::Struct {
				MacOS:Some(
					LibraryMaintain::Configuration::Binary::Notarize::MacOS::Struct {
						AppleID:Some(String::from("dev@example.com")),

						Issuer:None,

						KeyID:None,

						KeyPath:None,

						PasswordEnvironmentVariable:None,

						TeamID:None,
					},
				),
			},
		),

		..Empty()
	})
			.contains("binary.notarize.macos is configured")
	);

	assert!(
		PackageRefusal(LibraryMaintain::Configuration::Binary::Struct {
			Updater:Some(
				LibraryMaintain::Configuration::Binary::Updater::Struct {
					Enabled:Some(true),

					Endpoints:None,

					Pubkey:Some(String::from("public-key")),
				}
			),

			..Empty()
		})
		.contains("binary.updater is enabled with a pubkey")
	);
}

use crate::Support::PackageRefusal::Fn as PackageRefusal;
