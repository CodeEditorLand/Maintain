//! # Test::Export::Cases::package_verifies_configured_distribution_settings: Assert `package` verifies each configured distribution setting and refuses the fixture bundle when the artefact cannot be verified, naming the setting.

/// Assert `package` verifies each configured distribution setting and refuses
/// the fixture bundle when the artefact cannot be verified, naming the setting.
#[test]
fn Package_Verifies_Configured_Distribution_Settings() {
	let Empty = || {
		::ConfigurationCore::Binary::ConfigurationCoreBinary {
			IdentifierTemplate: None,

			NameTemplate: None,

			Notarize: None,

			Sign: None,

			Updater: None,

			VersionFormat: None,
		}
	};

	assert!(
		PackageRefusal(::ConfigurationCore::Binary::ConfigurationCoreBinary {
			Sign: Some(::ConfigurationCore::Binary::Sign::BinarySign {
				Linux: None,

				MacOS: Some(
					::ConfigurationCore::Binary::Sign::MacOS::SignMacOSRow {
						Entitlements: None,

						GatekeeperAssess: None,

						HardenedRuntime: None,

						Identity: Some(String::from(
							"Developer ID Application"
						)),
					},
				),

				Windows: None,
			}),

			..Empty()
		})
		.contains("binary.sign.macos.identity is set")
	);

	assert!(
		PackageRefusal(::ConfigurationCore::Binary::ConfigurationCoreBinary {
			Sign: Some(::ConfigurationCore::Binary::Sign::BinarySign {
				Linux: None,

				MacOS: None,

				Windows: Some(
					::ConfigurationCore::Binary::Sign::Windows::SignWindows {
						Certificate: Some(String::from("certificate.pfx")),

						TsaCanOnlyAccessURLs: None,

						Thumbprint: None,

						TimestampServer: None,
					},
				),
			}),

			..Empty()
		})
		.contains("binary.sign.windows is configured")
	);

	assert!(
		PackageRefusal(::ConfigurationCore::Binary::ConfigurationCoreBinary {
			Sign: Some(::ConfigurationCore::Binary::Sign::BinarySign {
				Linux: Some(
					::ConfigurationCore::Binary::Sign::Linux::SignLinux {
						GPGKey: Some(String::from("key-id")),

						GPGPassphraseEnvironmentVariable: None,
					},
				),

				MacOS: None,

				Windows: None,
			}),

			..Empty()
		})
		.contains("binary.sign.linux.gpg_key is set")
	);

	assert!(
		PackageRefusal(::ConfigurationCore::Binary::ConfigurationCoreBinary {
		Notarize:Some(
			::ConfigurationCore::Binary::Notarize::BinaryNotarize {
				MacOS:Some(
					::ConfigurationCore::Binary::Notarize::MacOS::NotarizeMacOS {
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
		PackageRefusal(::ConfigurationCore::Binary::ConfigurationCoreBinary {
			Updater: Some(
				::ConfigurationCore::Binary::Updater::BinaryUpdater {
					Enabled: Some(true),

					Endpoints: None,

					Pubkey: Some(String::from("public-key")),
				}
			),

			..Empty()
		})
		.contains("binary.updater is enabled with a pubkey")
	);
}

use crate::Support::PackageRefusal::Fn as PackageRefusal;
