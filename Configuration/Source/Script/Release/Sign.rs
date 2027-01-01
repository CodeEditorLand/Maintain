//! # Script::Release::Sign: sign the built Tauri bundle on each host
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <DryRun>) -> Type<()>`: dispatches by host to the platform
//!   signing flow and loads `ConfigurationCore::Binary::Sign::<Platform>` from
//!   `<LandRoot>/.vscode/land-config.json` when the file loads.
//! - macOS: checks `Entitlements.plist`, finds the `.app` in `bundle/macos`,
//!   copies the optional Air binary, strips extended attributes, re-signs with
//!   `codesign` and verifies the produced signature with `codesign --verify
//!   --deep --strict --verbose=2`; a failed verification refuses. `identity`
//!   selects the signing identity (default `-`), `entitlements` overrides the
//!   entitlements path (relative paths resolve below the Mountain directory),
//!   `hardened_runtime: true` adds `--options runtime` to `codesign` and
//!   `gatekeeper_assess: true` runs `spctl --assess` after signing. When
//!   `CopyToDesktop` is set it then copies the bundle to `~/Desktop`.
//! - Windows: signs every `.exe`/`.msi` installer in `bundle/nsis` and
//!   `bundle/msi` with `signtool sign /fd SHA256`, selecting the signing
//!   certificate from the file named by `binary.sign.windows.certificate` (`/f
//!   <certificate>`) or from the Windows certificate store by the SHA-1
//!   `binary.sign.windows.thumbprint` (`/sha1 <thumbprint>`); when both are set
//!   both flags are passed, adds `/tr <timestamp_server> /td SHA256` when a
//!   timestamp server is configured, adds `/p <password>` from
//!   `LAND_WINDOWS_CERTIFICATE_PASSWORD` when a certificate file is configured
//!   and the variable is set, then verifies each installer with `signtool
//!   verify /pa`.
//! - Linux: detach-signs every `.deb`/`.rpm`/`.AppImage` in `bundle/deb`,
//!   `bundle/rpm` and `bundle/appimage` with `gpg --batch --yes --armor
//!   --detach-sign --local-user <gpg_key>` into `<package>.asc`, adds
//!   `--pinentry-mode loopback --passphrase <secret>` when `gpg_passphrase_env`
//!   names a set variable, then verifies each signature with `gpg --verify`.
//! - `MUST` refuse a host without a signing flow (mechanism: the `match` on
//!   `std::env::consts::OS` returns `Enum::Refused`).
//! - `MUST` refuse a Windows host without either
//!   `binary.sign.windows.certificate` or `binary.sign.windows.thumbprint` and
//!   a Linux host without `binary.sign.linux.gpg_key` (mechanism:
//!   `Enum::Refused`).
//! - `MUST` refuse a configured `timestamp_server` outside a non-empty
//!   `tsa_can_only_access_urls` list and a configured `gpg_passphrase_env`
//!   whose variable is unset or empty (mechanism: `Enum::Refused`).
//! - `MUST` skip with a printed line when the platform's bundle directory holds
//!   no artefact to sign.
//! - `MUST NOT` copy, strip or sign when `<DryRun>` is true (mechanism: the
//!   `DryRun` checks in `Support::Copy::Copy::Fn`,
//!   `Support::Copy::CopyTree::Fn`, `Host::Desktop::Fn`,
//!   `Support::Copy::Executable::Fn` and `Support::Command::Run::Fn`).
//! - `MUST` route `xattr`, `codesign`, `spctl`, `signtool` and `gpg` through
//!   `Runtime::Command` (mechanism: `Support::Command::Run::Fn` calls
//!   `Command::Run::Fn`).
//! - `MUST NOT` print a secret: a password argument is masked in the printed
//!   command line (mechanism: `Support::Command::Run_Redacted::Fn`).
//!
//! ## Limits
//!
//! - Does not notarise: notarization is `Script::Release::Notarize`; a
//!   configured `binary.notarize.macos` block is left to that script rather
//!   than refused.
//! - Does not load a configuration that is absent or unparsable: it falls back
//!   to the built-in `Entitlements.plist` and the ad-hoc `-` identity on macOS,
//!   and refuses on Windows and Linux because no certificate or key is known.
//! - Does not report a desktop re-sign failure as an error: `Host::Desktop::Fn`
//!   prints a warning and continues.
//! - Does not check that a `.app` entry is a directory.
//! - Verifies only the signature it just produced: an already-signed artefact
//!   is verified by `Build::Driver::Export`; a notarization ticket is verified
//!   by `Script::Release::Notarize`.
//! - Does not validate the certificate-store thumbprint itself: the value is
//!   passed verbatim to `signtool /sha1`, which refuses an unknown or ambiguous
//!   certificate. A thumbprint flow reads the certificate from the store, so
//!   `LAND_WINDOWS_CERTIFICATE_PASSWORD` is not passed in that mode unless a
//!   certificate file is also configured.
//! - Does not validate the certificate file's password before `signtool` runs.
//!
//! Implementation detail: `Host::MacOS::Fn`, `Host::Windows::Fn`,
//! `Host::Linux::Fn`, `Host::Desktop::Fn`, `Verify::Strip::Fn`,
//! `Verify::Sign::Fn`, `Verify::Assess::Fn`, `Verify::VerifySignature::Fn`,
//! `Locate::Find::Fn`, `Locate::Find_Files::Fn`, `Support::Copy::Copy::Fn`,
//! `Support::Copy::CopyTree::Fn`, `Support::Copy::CopyEach::Fn`,
//! `Support::Copy::Executable::Fn`, `Locate::Resolve::Fn`,
//! `Support::Command::Run::Fn`, `Support::Command::Run_Redacted::Fn` and
//! `Support::Command::Setting::Fn` are the steps, used by `Fn` alone.

pub mod Host;

pub mod Locate;

pub mod Support;

pub mod Verify;

/// Sign the built Tauri bundle on the host's platform.
///
/// # Errors
///
/// Returns `Enum::Refused` when the host has no signing flow, when the
/// platform's signing material is not configured or does not exist (a Windows
/// host needs a `certificate` file or a `thumbprint`), when
/// `Entitlements.plist` is missing or unparsable on macOS, and when a
/// configured timestamp allowlist or passphrase variable cannot be honoured;
/// `Enum::IO` when a copy, strip or sign step cannot touch the filesystem; and
/// `Enum::Command` when `xattr`, `codesign`, `spctl`, `signtool` or `gpg`
/// exits non-zero.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> ErrorResultType<()> {

	let Mountain = LandRoot.join(
		crate::Script::Release::Sign::Support::Command::Setting::Fn(
			"MountainDir",

			"Element/Mountain",
		),
	);

	let Level = crate::Script::Release::Sign::Support::Command::Setting::Fn(
		"BundleLevel",

		"debug",
	);

	// The Land configuration's `binary.sign` blocks are read when the file is
	// present; an absent or unparsable file keeps the legacy built-in defaults
	// on macOS and is refused on Windows and Linux because no material is
	// known.
	let Config = crate::Configuration::Load::Fn(
		&LandRoot.join(".vscode").join("land-config.json"),
	)
	.ok();

	let Binary = Config.as_ref().and_then(|Each| Each.Binary.as_ref());

	match std::env::consts::OS {
		"macos" => {
			crate::Script::Release::Sign::Host::MacOS::Fn(
				LandRoot, &Mountain, &Level, Binary, DryRun,
			)
		},

		"windows" => {
			crate::Script::Release::Sign::Host::Windows::Fn(
				LandRoot, &Mountain, &Level, Binary, DryRun,
			)
		},

		"linux" => {
			crate::Script::Release::Sign::Host::Linux::Fn(
				LandRoot, &Mountain, &Level, Binary, DryRun,
			)
		},

		Other => {
			Err(RuntimeErrorEnum::Refused(format!(
				"signing is not implemented on {Other}; the supported hosts are \
				 macOS (codesign), Windows (signtool) and Linux (gpg)"
			)))
		},
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

use ::Runtime::Command;
