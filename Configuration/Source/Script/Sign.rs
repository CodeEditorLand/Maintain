//! # Script::Sign: sign the built Tauri bundle on each host
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <DryRun>) -> Type<()>`: dispatches by host to the platform
//!   signing flow and loads `Configuration::Binary::Sign::<Platform>` from
//!   `<LandRoot>/.vscode/land-config.json` when the file loads.
//! - macOS: checks `Entitlements.plist`, finds the `.app` in `bundle/macos`,
//!   copies the optional Air binary, strips extended attributes, re-signs with
//!   `codesign` and verifies the produced signature with
//!   `codesign --verify --deep --strict --verbose=2`; a failed verification
//!   refuses. `identity` selects the signing identity (default `-`),
//!   `entitlements` overrides the entitlements path (relative paths resolve
//!   below the Mountain directory), `hardened_runtime: true` adds
//!   `--options runtime` to `codesign` and `gatekeeper_assess: true` runs
//!   `spctl --assess` after signing. When `CopyToDesktop` is set it then copies
//!   the bundle to `~/Desktop`.
//! - Windows: signs every `.exe`/`.msi` installer in `bundle/nsis` and
//!   `bundle/msi` with `signtool sign /fd SHA256`, selecting the signing
//!   certificate from the file named by `binary.sign.windows.certificate`
//!   (`/f <certificate>`) or from the Windows certificate store by the SHA-1
//!   `binary.sign.windows.thumbprint` (`/sha1 <thumbprint>`); when both are set
//!   both flags are passed, adds `/tr <timestamp_server> /td SHA256` when a
//!   timestamp server is configured, adds `/p <password>` from
//!   `LAND_WINDOWS_CERTIFICATE_PASSWORD` when a certificate file is configured
//!   and the variable is set, then verifies each installer with `signtool
//!   verify /pa`.
//! - Linux: detach-signs every `.deb`/`.rpm`/`.AppImage` in `bundle/deb`,
//!   `bundle/rpm` and `bundle/appimage` with
//!   `gpg --batch --yes --armor --detach-sign --local-user <gpg_key>` into
//!   `<package>.asc`, adds `--pinentry-mode loopback --passphrase <secret>`
//!   when `gpg_passphrase_env` names a set variable, then verifies each
//!   signature with `gpg --verify`.
//! - `MUST` refuse a host without a signing flow (mechanism: the `match` on
//!   `std::env::consts::OS` returns `Enum::Refused`).
//! - `MUST` refuse a Windows host without either
//!   `binary.sign.windows.certificate` or `binary.sign.windows.thumbprint` and a
//!   Linux host without `binary.sign.linux.gpg_key` (mechanism:
//!   `Enum::Refused`).
//! - `MUST` refuse a configured `timestamp_server` outside a non-empty
//!   `tsa_can_only_access_urls` list and a configured `gpg_passphrase_env`
//!   whose variable is unset or empty (mechanism: `Enum::Refused`).
//! - `MUST` skip with a printed line when the platform's bundle directory holds
//!   no artefact to sign.
//! - `MUST NOT` copy, strip or sign when `<DryRun>` is true (mechanism: the
//!   `DryRun` checks in `Copy`, `CopyTree`, `Desktop`, `Executable` and `Run`).
//! - `MUST` route `xattr`, `codesign`, `spctl`, `signtool` and `gpg` through
//!   `Runtime::Command` (mechanism: `Run` calls `Command::Run::Fn`).
//! - `MUST NOT` print a secret: a password argument is masked in the printed
//!   command line (mechanism: `Run_Redacted`).
//!
//! ## Limits
//!
//! - Does not notarise: notarization is `Script::Notarize`; a configured
//!   `binary.notarize.macos` block is left to that script rather than refused.
//! - Does not load a configuration that is absent or unparsable: it falls back
//!   to the built-in `Entitlements.plist` and the ad-hoc `-` identity on macOS,
//!   and refuses on Windows and Linux because no certificate or key is known.
//! - Does not report a desktop re-sign failure as an error: `Desktop` prints a
//!   warning and continues.
//! - Does not check that a `.app` entry is a directory.
//! - Verifies only the signature it just produced: an already-signed artefact
//!   is verified by `Build::Export`; a notarization ticket is verified by
//!   `Script::Notarize`.
//! - Does not validate the certificate-store thumbprint itself: the value is
//!   passed verbatim to `signtool /sha1`, which refuses an unknown or ambiguous
//!   certificate. A thumbprint flow reads the certificate from the store, so
//!   `LAND_WINDOWS_CERTIFICATE_PASSWORD` is not passed in that mode unless a
//!   certificate file is also configured.
//! - Does not validate the certificate file's password before `signtool` runs.
//!
//! Implementation detail: `MacOS`, `Windows`, `Linux`, `Desktop`, `Strip`,
//! `Sign`, `Assess`, `VerifySignature`, `Find`, `Find_Files`, `Copy`,
//! `CopyTree`, `CopyEach`, `Executable`, `Resolve`, `Run`, `Run_Redacted` and
//! `Setting` are the steps, used by `Fn` alone.

use std::{
	fs,
	path::{Path, PathBuf},
};

use crate::Runtime::{
	Command,
	Error::{Enum, Result::Type},
};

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
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<()> {
	let Mountain = LandRoot.join(Setting("MountainDir", "Element/Mountain"));

	let Level = Setting("BundleLevel", "debug");

	// The Land configuration's `binary.sign` blocks are read when the file is
	// present; an absent or unparsable file keeps the legacy built-in defaults
	// on macOS and is refused on Windows and Linux because no material is known.
	let Config = crate::Configuration::Load::Fn(
		&LandRoot.join(".vscode").join("land-config.json"),
	)
	.ok();

	let Binary = Config.as_ref().and_then(|Each| Each.Binary.as_ref());

	match std::env::consts::OS {
		"macos" => MacOS(LandRoot, &Mountain, &Level, Binary, DryRun),

		"windows" => Windows(LandRoot, &Mountain, &Level, Binary, DryRun),

		"linux" => Linux(LandRoot, &Mountain, &Level, Binary, DryRun),

		Other => {
			Err(Enum::Refused(format!(
				"signing is not implemented on {Other}; the supported hosts are \
				 macOS (codesign), Windows (signtool) and Linux (gpg)"
			)))
		},
	}
}

/// The macOS signing flow: entitlements, Air copy, `xattr`, `codesign` and
/// verification.
fn MacOS(
	LandRoot:&Path,

	Mountain:&Path,

	Level:&str,

	Binary:Option<&crate::Configuration::Binary::Struct>,

	DryRun:bool,
) -> Type<()> {
	let SignSettings = Binary
		.and_then(|Each| Each.Sign.as_ref())
		.and_then(|Each| Each.MacOS.as_ref());

	let Entitlements = match SignSettings
		.and_then(|Each| Each.Entitlements.as_deref())
		.filter(|Each| !Each.trim().is_empty())
	{
		Some(Configured) => {
			let Path = Path::new(Configured);

			if Path.is_absolute() {
				Path.to_path_buf()
			} else {
				Mountain.join(Path)
			}
		},

		None => Mountain.join("Entitlements.plist"),
	};

	let Identity = SignSettings
		.and_then(|Each| Each.Identity.as_deref())
		.filter(|Each| !Each.trim().is_empty())
		.unwrap_or("-");

	let HardenedRuntime = SignSettings
		.and_then(|Each| Each.HardenedRuntime)
		.unwrap_or(false);

	let GatekeeperAssess = SignSettings
		.and_then(|Each| Each.GatekeeperAssess)
		.unwrap_or(false);

	M!(Guard(
		Entitlements.is_file(),
		Enum::Refused(format!(
			"Entitlements.plist not found at {}",
			Entitlements.display()
		))
	));

	match plist::from_bytes::<plist::Value>(
		&fs::read(&Entitlements).map_err(Enum::IO)?,
	) {
		Ok(_) => {},

		Err(Cause) => {
			return Err(Enum::Refused(format!(
				"{} failed to parse: {}",
				Entitlements.display(),
				Cause
			)));
		},
	}

	let Bundle = Mountain.join("Target").join(Level).join("bundle/macos");

	let App = M!(Take_Some_Or(Find(&Bundle)?, App, {
		println!("sign\tskipped\tno .app in {}", Bundle.display());

		return Ok(());
	}));

	let AppName = match App.file_name() {
		Some(Name) => Name.to_string_lossy().into_owned(),

		None => "App.app".to_string(),
	};

	// The Air binary carries the host executable suffix (`Air.exe` on Windows)
	// while the bundle resource keeps the same name the runtime resolves.
	let AirName = format!("Air{}", std::env::consts::EXE_SUFFIX);

	let Air = LandRoot.join("Element/Air/Target").join(Level).join(&AirName);

	if Air.is_file() {
		println!("sign\tair\t{}", Air.display());

		let At = App.join("Contents/Resources").join(&AirName);

		Copy(&Air, &At, DryRun)?;

		Executable(&At, DryRun)?;
	} else {
		println!("sign\tair\tmissing {}", Air.display());
	}

	println!("sign\tsign\t{} ({})", AppName, Level);

	Strip(LandRoot, &App, DryRun)?;

	Sign(LandRoot, &Entitlements, &App, Identity, HardenedRuntime, DryRun)?;

	VerifySignature(LandRoot, &App, DryRun)?;

	if GatekeeperAssess {
		Assess(LandRoot, &App, DryRun)?;
	}

	if std::env::var("CopyToDesktop").is_ok() {
		Desktop(
			LandRoot,
			&Entitlements,
			&App,
			&AppName,
			Identity,
			HardenedRuntime,
			DryRun,
		)?;
	}

	Ok(())
}

/// The Windows signing flow: `signtool sign` and `signtool verify` over the
/// installers in `bundle/nsis` and `bundle/msi`.
fn Windows(
	LandRoot:&Path,

	Mountain:&Path,

	Level:&str,

	Binary:Option<&crate::Configuration::Binary::Struct>,

	DryRun:bool,
) -> Type<()> {
	let Settings = Binary
		.and_then(|Each| Each.Sign.as_ref())
		.and_then(|Each| Each.Windows.as_ref());

	let Certificate = Settings
		.and_then(|Each| Each.Certificate.as_deref())
		.map(str::trim)
		.filter(|Each| !Each.is_empty())
		.map(|Each| Resolve(Mountain, Each));

	let Thumbprint = Settings
		.and_then(|Each| Each.Thumbprint.as_deref())
		.map(str::trim)
		.filter(|Each| !Each.is_empty())
		.map(str::to_string);

	if Certificate.is_none() && Thumbprint.is_none() {
		return Err(Enum::Refused(String::from(
			"binary.sign.windows.certificate and binary.sign.windows.thumbprint \
			 are both unset; signtool signing needs a certificate file or a \
			 certificate-store thumbprint",
		)));
	}

	if let Some(Certificate) = &Certificate {
		M!(Guard(
			Certificate.is_file(),
			Enum::Refused(format!(
				"binary.sign.windows.certificate does not exist: {}",
				Certificate.display()
			))
		));
	}

	let Timestamp = Settings
		.and_then(|Each| Each.TimestampServer.as_deref())
		.filter(|Each| !Each.trim().is_empty());

	let Allowed = Settings
		.and_then(|Each| Each.TsaCanOnlyAccessURLs.as_deref())
		.filter(|Each| !Each.is_empty());

	if let (Some(Server), Some(Allowed)) = (Timestamp, Allowed) {
		if !Allowed.iter().any(|Each| Each.as_str() == Server) {
			return Err(Enum::Refused(format!(
				"binary.sign.windows.timestamp_server `{Server}` is not in \
				 tsa_can_only_access_urls"
			)));
		}
	}

	let Password = std::env::var("LAND_WINDOWS_CERTIFICATE_PASSWORD")
		.ok()
		.filter(|Each| !Each.is_empty());

	let Bundle = Mountain.join("Target").join(Level).join("bundle");

	let Installers = Find_Files(
		&[Bundle.join("nsis"), Bundle.join("msi")],
		&["exe", "msi"],
	)?;

	if Installers.is_empty() {
		println!(
			"sign\tskipped\tno .exe/.msi installer in {}",
			Bundle.display()
		);

		return Ok(());
	}

	for Installer in &Installers {
		println!("sign\tsigntool\t{}", Installer.display());

		let mut Arguments:Vec<String> = vec![
			"sign".to_string(),
			"/fd".to_string(),
			"SHA256".to_string(),
		];

		if let Some(Certificate) = &Certificate {
			Arguments.push("/f".to_string());

			Arguments.push(Certificate.display().to_string());
		}

		if let Some(Thumbprint) = &Thumbprint {
			Arguments.push("/sha1".to_string());

			Arguments.push(Thumbprint.clone());
		}

		if let Some(Server) = Timestamp {
			Arguments.push("/tr".to_string());

			Arguments.push(Server.to_string());

			Arguments.push("/td".to_string());

			Arguments.push("SHA256".to_string());
		}

		// `/p` unlocks a certificate file passed with `/f`; a certificate-store
		// thumbprint needs no password, so a stray environment value is not
		// forwarded in that mode.
		if let (Some(Password), Some(_)) = (&Password, &Certificate) {
			Arguments.push("/p".to_string());

			Arguments.push(Password.clone());
		}

		Arguments.push(Installer.display().to_string());

		let Secrets:Vec<String> = Password.iter().cloned().collect();

		Run_Redacted(LandRoot, "signtool", &Arguments, &Secrets, DryRun)?;

		Run(
			LandRoot,
			"signtool",
			&[
				"verify".to_string(),
				"/pa".to_string(),
				Installer.display().to_string(),
			],
			DryRun,
		)?;
	}

	Ok(())
}

/// The Linux signing flow: `gpg --detach-sign` and `gpg --verify` over the
/// packages in `bundle/deb`, `bundle/rpm` and `bundle/appimage`.
fn Linux(
	LandRoot:&Path,

	Mountain:&Path,

	Level:&str,

	Binary:Option<&crate::Configuration::Binary::Struct>,

	DryRun:bool,
) -> Type<()> {
	let Settings = Binary
		.and_then(|Each| Each.Sign.as_ref())
		.and_then(|Each| Each.Linux.as_ref());

	let Key = Settings
		.and_then(|Each| Each.GPGKey.as_deref())
		.filter(|Each| !Each.trim().is_empty())
		.ok_or_else(|| {
			Enum::Refused(String::from(
				"binary.sign.linux.gpg_key is not set; gpg signing needs a key id",
			))
		})?;

	let Password = match Settings
		.and_then(|Each| Each.GPGPassphraseEnvironmentVariable.as_deref())
		.filter(|Each| !Each.trim().is_empty())
	{
		Some(Name) => {
			let Value = std::env::var(Name)
				.ok()
				.filter(|Each| !Each.is_empty());

			Some(Value.ok_or_else(|| {
				Enum::Refused(format!(
					"binary.sign.linux.gpg_passphrase_env names `{Name}` but \
					 that environment variable is unset or empty"
				))
			})?)
		},

		None => None,
	};

	let Bundle = Mountain.join("Target").join(Level).join("bundle");

	let Packages = Find_Files(
		&[
			Bundle.join("deb"),
			Bundle.join("rpm"),
			Bundle.join("appimage"),
		],
		&["deb", "rpm", "appimage"],
	)?;

	if Packages.is_empty() {
		println!(
			"sign\tskipped\tno .deb/.rpm/.AppImage in {}",
			Bundle.display()
		);

		return Ok(());
	}

	for Package in &Packages {
		let Signature = PathBuf::from(format!("{}.asc", Package.display()));

		println!("sign\tgpg\t{}", Package.display());

		let mut Arguments:Vec<String> = vec![
			"--batch".to_string(),
			"--yes".to_string(),
			"--armor".to_string(),
			"--detach-sign".to_string(),
			"--local-user".to_string(),
			Key.to_string(),
		];

		if let Some(Password) = &Password {
			Arguments.push("--pinentry-mode".to_string());

			Arguments.push("loopback".to_string());

			Arguments.push("--passphrase".to_string());

			Arguments.push(Password.clone());
		}

		Arguments.push("--output".to_string());

		Arguments.push(Signature.display().to_string());

		Arguments.push(Package.display().to_string());

		let Secrets:Vec<String> = Password.iter().cloned().collect();

		Run_Redacted(LandRoot, "gpg", &Arguments, &Secrets, DryRun)?;

		Run(
			LandRoot,
			"gpg",
			&[
				"--verify".to_string(),
				Signature.display().to_string(),
				Package.display().to_string(),
			],
			DryRun,
		)?;
	}

	Ok(())
}

/// The desktop copy the shell made when `CopyToDesktop` was set.
fn Desktop(
	LandRoot:&Path,

	Entitlements:&Path,

	App:&Path,

	AppName:&str,

	Identity:&str,

	HardenedRuntime:bool,

	DryRun:bool,
) -> Type<()> {
	let At = PathBuf::from(M!(std::env::var("HOME") |> Default))
		.join("Desktop")
		.join(AppName);

	println!("sign\tdesktop\t{}", At.display());

	if !DryRun {
		match fs::remove_dir_all(&At) {
			Ok(()) => {},

			Err(Cause) => {
				if Cause.kind() != std::io::ErrorKind::NotFound {
					return Err(Enum::IO(Cause));
				}
			},
		}
	}

	CopyTree(App, &At, DryRun)?;

	Strip(LandRoot, &At, DryRun)?;

	match Sign(LandRoot, Entitlements, &At, Identity, HardenedRuntime, DryRun)
	{
		Ok(()) => {},

		Err(_) => {
			println!("sign\tdesktop\twarning: re-sign failed");
		},
	}

	Ok(())
}

/// The `xattr -cr` step the shell ran before signing.
fn Strip(LandRoot:&Path, App:&Path, DryRun:bool) -> Type<()> {
	Run(
		LandRoot,
		"xattr",
		&["-cr".to_string(), App.display().to_string()],
		DryRun,
	)
}

/// The `codesign` step the shell ran.
fn Sign(
	LandRoot:&Path,

	Entitlements:&Path,

	App:&Path,

	Identity:&str,

	HardenedRuntime:bool,

	DryRun:bool,
) -> Type<()> {
	let mut Arguments:Vec<String> = vec![
		"--force".to_string(),
		"--deep".to_string(),
		"--sign".to_string(),
		Identity.to_string(),
		"--entitlements".to_string(),
		Entitlements.display().to_string(),
	];

	if HardenedRuntime {
		Arguments.push("--options".to_string());

		Arguments.push("runtime".to_string());
	}

	Arguments.push(App.display().to_string());

	Run(
		LandRoot,
		"codesign",
		&Arguments,
		DryRun,
	)
}

/// The `spctl --assess` step a configured `gatekeeper_assess: true` asks for.
fn Assess(LandRoot:&Path, App:&Path, DryRun:bool) -> Type<()> {
	Run(
		LandRoot,
		"spctl",
		&[
			"--assess".to_string(),
			"--type".to_string(),
			"execute".to_string(),
			"--verbose".to_string(),
			App.display().to_string(),
		],
		DryRun,
	)
}

/// Verify the signature `Sign` just produced with `codesign --verify`.
///
/// `--deep` covers nested code and the copied Air binary; `--strict` rejects
/// resources that are not sealed by the signature. A non-zero exit is
/// returned as `Enum::Command` by `Run`.
fn VerifySignature(LandRoot:&Path, App:&Path, DryRun:bool) -> Type<()> {
	Run(
		LandRoot,
		"codesign",
		&[
			"--verify".to_string(),
			"--deep".to_string(),
			"--strict".to_string(),
			"--verbose".to_string(),
			"2".to_string(),
			App.display().to_string(),
		],
		DryRun,
	)
}

/// Find the first entry with an `app` extension directly inside one bundle
/// directory.
fn Find(Bundle:&Path) -> Type<Option<PathBuf>> {
	let Entries = Compositional::Recover! {
		Result: fs::read_dir(Bundle),

		Miss: return Ok(None),
	};

	let mut Apps:Vec<PathBuf> = Vec::new();

	for Each in Entries {
		let Entry = Each.map_err(Enum::IO)?;

		let At = Entry.path();

		if (At).extension().and_then(|Each| Each.to_str()) == Some("app") {
			Apps.push(At);
		}
	}

	Apps.sort();

	Ok(Apps.into_iter().next())
}

/// Every regular file with one of `Extensions` directly inside one of
/// `Directories`, sorted; a missing directory contributes nothing.
fn Find_Files(
	Directories:&[PathBuf],

	Extensions:&[&str],
) -> Type<Vec<PathBuf>> {
	let mut Files:Vec<PathBuf> = Vec::new();

	for Directory in Directories {
		let Entries = match fs::read_dir(Directory) {
			Ok(Entries) => Entries,

			Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => continue,

			Err(Cause) => return Err(Enum::IO(Cause)),
		};

		for Each in Entries {
			let Entry = Each.map_err(Enum::IO)?;

			let At = Entry.path();

			if !At.is_file() {
				continue;
			}

			let Extension = At
				.extension()
				.and_then(|Each| Each.to_str())
				.unwrap_or("")
				.to_ascii_lowercase();

			if Extensions
				.iter()
				.any(|Each| Each.eq_ignore_ascii_case(&Extension))
			{
				Files.push(At);
			}
		}
	}

	Files.sort();

	Ok(Files)
}

/// Resolve a configured path against the Mountain directory when relative.
fn Resolve(Mountain:&Path, Configured:&str) -> PathBuf {
	let Path = Path::new(Configured);

	match Path.is_absolute() {
		true => Path.to_path_buf(),

		false => Mountain.join(Path),
	}
}

/// Copy one file, creating its parent directory.
fn Copy(From:&Path, To:&Path, DryRun:bool) -> Type<()> {
	println!("sign\tcopy\t{} -> {}", From.display(), To.display());

	match DryRun {
		true => Ok(()),

		false => {
			match To.parent() {
				Some(Parent) => {
					fs::create_dir_all(Parent)?;
				},

				None => {},
			}

			fs::copy(From, To).map(|_| ()).map_err(Enum::IO)
		},
	}
}

/// Copy one tree, creating every parent directory.
fn CopyTree(From:&Path, To:&Path, DryRun:bool) -> Type<()> {
	println!("sign\tcopy\t{} -> {}", From.display(), To.display());

	match DryRun {
		true => Ok(()),

		false => CopyEach(From, To),
	}
}

/// Copy one path, recursing when it is a directory.
fn CopyEach(From:&Path, To:&Path) -> Type<()> {
	if fs::metadata(From).map_err(Enum::IO)?.is_dir() {
		fs::create_dir_all(To)?;

		for Each in fs::read_dir(From).map_err(Enum::IO)? {
			let Entry = Each.map_err(Enum::IO)?;

			CopyEach(&Entry.path(), &To.join(Entry.file_name()))?;
		}

		return Ok(());
	}

	fs::copy(From, To).map(|_| ()).map_err(Enum::IO)
}

/// Mark one copied binary executable.
fn Executable(At:&Path, DryRun:bool) -> Type<()> {
	println!("sign\texecutable\t{}", At.display());

	if DryRun {
		return Ok(());
	}

	#[cfg(unix)]
	{
		use std::os::unix::fs::PermissionsExt;

		let mut Permissions = fs::metadata(At).map_err(Enum::IO)?.permissions();

		Permissions.set_mode(0o755);

		fs::set_permissions(At, Permissions).map_err(Enum::IO)?;
	}

	Ok(())
}

/// Run one program through the command seam, or print it in a dry run.
fn Run(LandRoot:&Path, Program:&str, Args:&[String], DryRun:bool) -> Type<()> {
	Run_Redacted(LandRoot, Program, Args, &[], DryRun)
}

/// Run one program through the command seam, masking each secret argument in
/// the printed command line and in dry runs.
fn Run_Redacted(
	LandRoot:&Path,

	Program:&str,

	Args:&[String],

	Secrets:&[String],

	DryRun:bool,
) -> Type<()> {
	let Borrowed:Vec<&str> = Args.iter().map(|Each| Each.as_str()).collect();

	let Printed:Vec<String> = Args
		.iter()
		.map(|Each| {
			match Secrets
				.iter()
				.any(|Secret| !Secret.is_empty() && Secret == Each)
			{
				true => String::from("***"),

				false => Each.clone(),
			}
		})
		.collect();

	println!("{}\t{}", Program, Printed.join(" "));

	match DryRun {
		true => Ok(()),

		false => {
			let Done = Command::Run::Fn(Program, &Borrowed, LandRoot)?;

			match Done.Code {
				0 => Ok(()),

				_ => {
					Err(Enum::Command(format!(
						"{}: {}",
						Program,
						Done.Stderr.trim()
					)))
				},
			}
		},
	}
}

/// One environment setting, or the shell's default.
fn Setting(Key:&str, Fallback:&str) -> String {
	match std::env::var(Key) {
		Ok(Value) if !Value.is_empty() => Value,

		_ => Fallback.to_string(),
	}
}
