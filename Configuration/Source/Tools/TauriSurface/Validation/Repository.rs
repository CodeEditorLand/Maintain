//! # Tools::TauriSurface::Validation::Repository: validate the whole repository. Never panics on a malformed input; every failure is reported in `Errors` or `Warnings`.
//!
//! ## Contract
//!
//! - `Fn`: Validate the whole repository. Never panics on a malformed input; every failure is reported in `Errors` or `Warnings`.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Validate the whole repository. Never panics on a malformed input; every
/// failure is reported in `Errors` or `Warnings`.
pub fn Fn(Root: &std::path::Path) -> Validation {
	let mut Result = Validation::default();

	let Rendered = match RenderArtifacts(Root) {
		Ok(Rendered) => Rendered,

		Err(Cause) => {
			Result.Errors.push(Cause);

			return Result;
		},
	};

	Result.RegisteredCommands = Rendered.Commands.len();

	Result.RegisteredWireNames = Rendered
		.Commands
		.iter()
		.map(|Each| Each.Wire.clone())
		.collect::<BBTreeSet<_>>()
		.len();

	Result.RequiredWebviewPermissions =
		Rendered.Required.keys().cloned().collect();

	Result.ProfileCount = Rendered.Profiles.len();

	Result.ProfileSurfaces = DedupeProfileSurfaces(&Rendered.Profiles).0.len();

	// --- App permission file freshness + ACL completeness ---
	let PermissionsText =
		match Hosted::Scan::File::Text(&Root.join(PERMISSIONS)) {
			Ok(Text) => Some(Text),

			Err(Cause) => {
				Result.Errors.push(format!("{PERMISSIONS}: {Cause}"));

				None
			},
		};

	let Parsed = match &PermissionsText {
		Some(Text) => {
			match ParsePermissionsTOML(Text) {
				Ok(Parsed) => Some(Parsed),

				Err(Cause) => {
					Result
						.Errors
						.push(format!("{PERMISSIONS}: invalid TOML ({Cause})"));

					None
				},
			}
		},

		None => None,
	};

	if let Some(Parsed) = &Parsed {
		let Allowed = Parsed.Allow.iter().cloned().collect::<BBTreeSet<_>>();

		let RegisteredWire = Rendered
			.Commands
			.iter()
			.map(|Each| Each.Wire.clone())
			.collect::<BBTreeSet<_>>();

		for Wire in &RegisteredWire {
			if !Allowed.contains(Wire) {
				Result.Errors.push(format!(
					"{PERMISSIONS}: registered command \"{Wire}\" is missing from commands.allow (Tauri ACL will reject it)"
				));
			}
		}

		for Wire in &Allowed {
			if !RegisteredWire.contains(Wire) {
				Result.Errors.push(format!(
					"{PERMISSIONS}: allowed command \"{Wire}\" is not registered by generate_handler!"
				));
			}
		}

		let mut Counts: BBTreeMap<&str, usize> = BBTreeMap::new();

		for Wire in &Parsed.Allow {
			*Counts.entry(Wire.as_str()).or_insert(0) += 1;
		}

		for (Wire, Count) in Counts {
			if Count > 1 {
				Result.Errors.push(format!(
					"{PERMISSIONS}: duplicate commands.allow entry \"{Wire}\""
				));
			}
		}

		for Aggregate in &Parsed.AggregatePermissions {
			if !Parsed.Identifiers.contains(Aggregate) {
				Result.Errors.push(format!(
					"{PERMISSIONS}: [default] references unknown permission \"{Aggregate}\""
				));
			}
		}
	}

	// --- Capabilities: freshness, validity, minimality ---
	let Catalog = LoadPermissionCatalog(Root);

	for (Name, Policy) in &Rendered.Descriptor.Capabilities {
		let RelativePath = format!("{CAPABILITIES_DIR}/{Name}.json");

		let AbsolutePath = Root.join(&RelativePath);

		// Missing and stale artifacts are reported once by
		// `Hosted::Derivation::Drift::Verify_Outputs` below; this loop keeps
		// only the semantic capability/ACL/CSP checks over the committed text.
		if !AbsolutePath.exists() {
			continue;
		}

		let ActualText = match Hosted::Scan::File::Text(&AbsolutePath) {
			Ok(Text) => Text,

			Err(Cause) => {
				Result.Errors.push(format!("{RelativePath}: {Cause}"));

				continue;
			},
		};

		let Actual: serde_json::Value = match serde_json::from_str(&ActualText)
		{
			Ok(Value) => Value,

			Err(Cause) => {
				Result
					.Errors
					.push(format!("{RelativePath}: invalid JSON ({Cause})"));

				continue;
			},
		};

		let ActualIdentifier = Actual
			.get("identifier")
			.map(JsDisplay)
			.unwrap_or_else(|| "undefined".to_string());

		if Actual.get("identifier").and_then(|Each| Each.as_str())
			!= Some(Name.as_str())
		{
			Result.Errors.push(format!(
				"{RelativePath}: identifier \"{ActualIdentifier}\" must equal \"{Name}\""
			));
		}

		if !Actual
			.get("windows")
			.and_then(|Each| Each.as_array())
			.map(|Each| !Each.is_empty())
			.unwrap_or(false)
		{
			Result.Errors.push(format!(
				"{RelativePath}: windows must be a non-empty array"
			));
		}

		let Some(PermissionValues) =
			Actual.get("permissions").and_then(|Each| Each.as_array())
		else {
			Result
				.Errors
				.push(format!("{RelativePath}: permissions must be an array"));

			continue;
		};

		let Permissions = PermissionValues
			.iter()
			.map(|Each| {
				match Each.as_str() {
					Some(Text) => Text.to_string(),

					None => JsDisplay(Each),
				}
			})
			.collect::<Vec<_>>();

		let PermissionResult =
			ValidateCapabilityPermissions(&Permissions, &Catalog);

		for Message in PermissionResult.Errors {
			Result.Errors.push(format!("{RelativePath}: {Message}"));
		}

		for Redundant in PermissionResult.Redundant {
			Result.Errors.push(format!(
				"{RelativePath}: \"{}\" is already implied by \"{}\"; remove the redundant grant",

				Redundant.Permission, Redundant.Aggregate
			));
		}

		let AppPermissions =
			Policy.App_Permissions.iter().cloned().collect::<BBTreeSet<_>>();

		let Granted = Permissions.iter().cloned().collect::<BBTreeSet<_>>();

		for Permission in Rendered.Required.keys() {
			if !Granted.contains(Permission) {
				let Reason = Rendered
					.Required
					.get(Permission)
					.and_then(|Each| Each.iter().next())
					.cloned()
					.unwrap_or_default();

				Result.Errors.push(format!(
					"{RelativePath}: missing \"{Permission}\" required by {Reason}"
				));
			}
		}

		for Permission in &Granted {
			if Rendered.Required.contains_key(Permission)
				|| AppPermissions.contains(Permission)
			{
				continue;
			}

			Result.Errors.push(format!(
				"{RelativePath}: unused permission \"{Permission}\" (not required by webview sources or appPermissions)"
			));
		}

		if let Some(URLs) =
			Actual.pointer("/remote/urls").and_then(|Each| Each.as_array())
		{
			for URL in URLs {
				if let Some(URL) = URL.as_str() {
					if !IsLoopbackPattern(URL) {
						Result.Errors.push(format!(
							"{RelativePath}: remote URL \"{URL}\" is not a loopback http(s) pattern"
						));
					}
				}
			}
		}
	}

	if Rendered.Descriptor.Capabilities.is_empty() {
		Result.Errors.push(format!("{DESCRIPTOR}: no capabilities declared"));
	}

	// --- Per-profile projection: least privilege, validity, determinism ---
	//
	// Every projection is checked against the same sources it is rendered
	// from: the registered handlers and their cfg gates, the descriptor's
	// primary policy and the required webview permissions. A profile may never
	// grant a command that is not registered, a gated command whose feature is
	// not enabled, or a permission the webview does not require.
	let RegisteredWire = Rendered
		.Commands
		.iter()
		.map(|Each| Each.Wire.clone())
		.collect::<BBTreeSet<_>>();

	let RequiredSet =
		Rendered.Required.keys().cloned().collect::<BBTreeSet<_>>();

	let PrimaryPolicy = PrimaryPolicy(&Rendered.Descriptor);

	let AggregateGranted =
		BuildCapability("default", &PrimaryPolicy, &RequiredSet)
			.Permissions
			.into_iter()
			.collect::<BBTreeSet<_>>();

	let OtherAppPermissions = PrimaryPolicy
		.App_Permissions
		.iter()
		.filter(|Each| Each.as_str() != "default")
		.cloned()
		.collect::<BBTreeSet<_>>();

	let mut ProfileNames = BBTreeSet::new();

	for Projection in &Rendered.Profiles {
		let Label = format!("profile {}", Projection.Profile);

		if Projection.Profile.is_empty() {
			Result
				.Errors
				.push("profile projection: empty profile name".to_string());
		}

		if !ProfileNames.insert(Projection.Profile.clone()) {
			Result
				.Errors
				.push(format!("{Label}: duplicate profile projection row"));
		}

		if Projection.CapabilityIdentifier
			!= ProfileCapabilityIdentifier(&Projection.Profile)
		{
			Result.Errors.push(format!(
				"{Label}: capability identifier \"{}\" must be \"{}\"",
				Projection.CapabilityIdentifier,
				ProfileCapabilityIdentifier(&Projection.Profile)
			));
		}

		if Projection.PermissionIdentifier
			!= ProfilePermissionIdentifier(&Projection.Profile)
		{
			Result.Errors.push(format!(
				"{Label}: permission identifier \"{}\" must be \"{}\"",
				Projection.PermissionIdentifier,
				ProfilePermissionIdentifier(&Projection.Profile)
			));
		}

		if Projection.CapabilityIdentifier == "default"
			|| Projection.PermissionIdentifier == "default"
			|| Projection.PermissionIdentifier == "allow-mountain-commands"
		{
			Result.Errors.push(format!(
				"{Label}: projection must not reuse the aggregate capability or permission identifier"
			));
		}

		let Enabled =
			Projection.Features.iter().cloned().collect::<BBTreeSet<_>>();

		let Expected = CommandsForFeatures(&Rendered.Commands, &Enabled);

		if Projection.AllowedCommands != Expected {
			Result.Errors.push(format!(
				"{Label}: allowed commands are not the exact CommandsForFeatures projection"
			));
		}

		if !Projection.AllowedCommands.windows(2).all(|Pair| Pair[0] < Pair[1])
		{
			Result.Errors.push(format!(
				"{Label}: allowed commands must be sorted and unique"
			));
		}

		for Wire in &Projection.AllowedCommands {
			if !RegisteredWire.contains(Wire) {
				Result.Errors.push(format!(
					"{Label}: allowed command \"{Wire}\" is not registered by generate_handler!"
				));
			}

			if !Expected.contains(Wire) {
				Result.Errors.push(format!(
					"{Label}: allowed command \"{Wire}\" is outside the least-privilege projection"
				));
			}
		}

		for Command in &Rendered.Commands {
			if Command.Cfg.is_empty() {
				if !Projection.AllowedCommands.contains(&Command.Wire) {
					Result.Errors.push(format!(
						"{Label}: ungated registered command \"{}\" is missing from the projection",

						Command.Wire
					));
				}

				continue;
			}

			let Active =
				Command.Cfg.iter().any(|Feature| Enabled.contains(Feature));

			let Listed = Projection.AllowedCommands.contains(&Command.Wire);

			if Active && !Listed {
				Result.Errors.push(format!(
					"{Label}: active gated command \"{}\" is missing from the projection",
					Command.Wire
				));
			}

			if !Active && Listed {
				Result.Errors.push(format!(
					"{Label}: gated command \"{}\" is allowed without enabling any of its features ({})",

					Command.Wire,

					Command.Cfg.join(", ")
				));
			}
		}

		let PermissionResult =
			ValidateCapabilityPermissions(&Projection.Permissions, &Catalog);

		for Message in PermissionResult.Errors {
			Result.Errors.push(format!("{Label}: {Message}"));
		}

		for Redundant in PermissionResult.Redundant {
			Result.Errors.push(format!(
				"{Label}: \"{}\" is already implied by \"{}\"; remove the redundant grant",
				Redundant.Permission, Redundant.Aggregate
			));
		}

		let Granted =
			Projection.Permissions.iter().cloned().collect::<BBTreeSet<_>>();

		for Permission in &RequiredSet {
			if !Granted.contains(Permission) {
				Result.Errors.push(format!(
					"{Label}: missing required webview permission \"{Permission}\""
				));
			}
		}

		if !Granted.contains(&Projection.PermissionIdentifier) {
			Result.Errors.push(format!(
				"{Label}: missing profile command permission \"{}\"",
				Projection.PermissionIdentifier
			));
		}

		for Permission in &Granted {
			if Permission == &Projection.PermissionIdentifier {
				continue;
			}

			if !RequiredSet.contains(Permission)
				&& !OtherAppPermissions.contains(Permission)
			{
				Result.Errors.push(format!(
					"{Label}: unused permission \"{Permission}\" (not required by webview sources or appPermissions)"
				));
			}

			if !AggregateGranted.contains(Permission) {
				Result.Errors.push(format!(
					"{Label}: permission \"{Permission}\" is not granted by the aggregate capability"
				));
			}
		}

		match ParsePermissionsTOML(&Projection.PermissionTOML) {
			Ok(Parsed) => {
				if Parsed.Identifiers
					!= vec![Projection.PermissionIdentifier.clone()]
				{
					Result.Errors.push(format!(
						"{Label}: permission TOML must declare exactly \"{}\"",
						Projection.PermissionIdentifier
					));
				}

				if Parsed.Allow != Projection.AllowedCommands {
					Result.Errors.push(format!(
						"{Label}: permission TOML commands.allow is not the exact projected allow-list"
					));
				}

				if !Parsed.AggregatePermissions.is_empty() {
					Result.Errors.push(format!(
						"{Label}: permission TOML must not declare a [default] aggregate"
					));
				}
			},

			Err(Cause) => {
				Result.Errors.push(format!(
					"{Label}: permission TOML is invalid ({Cause})"
				));
			},
		}

		match serde_json::from_str::<serde_json::Value>(
			&Projection.CapabilityJSON,
		) {
			Ok(Value) => {
				let Identifier = Value
					.get("identifier")
					.and_then(|Each| Each.as_str())
					.unwrap_or("");

				if Identifier != Projection.CapabilityIdentifier {
					Result.Errors.push(format!(
						"{Label}: capability identifier \"{Identifier}\" must equal \"{}\"",
						Projection.CapabilityIdentifier
					));
				}

				if Value
					.get("permissions")
					.and_then(|Each| Each.as_array())
					.map(|Items| {
						Items
							.iter()
							.filter_map(|Each| Each.as_str().map(String::from))
							.collect::<Vec<_>>()
					})
					.unwrap_or_default()
					!= Projection.Permissions
				{
					Result.Errors.push(format!(
						"{Label}: capability permissions differ from the projected permission list"
					));
				}

				if !Value
					.get("windows")
					.and_then(|Each| Each.as_array())
					.map(|Each| !Each.is_empty())
					.unwrap_or(false)
				{
					Result.Errors.push(format!(
						"{Label}: capability windows must be a non-empty array"
					));
				}

				if let Some(URLs) = Value
					.pointer("/remote/urls")
					.and_then(|Each| Each.as_array())
				{
					for URL in URLs {
						if let Some(URL) = URL.as_str() {
							if !IsLoopbackPattern(URL) {
								Result.Errors.push(format!(
									"{Label}: remote URL \"{URL}\" is not a loopback http(s) pattern"
								));
							}
						}
					}
				}
			},

			Err(Cause) => {
				Result.Errors.push(format!(
					"{Label}: capability JSON is invalid ({Cause})"
				));
			},
		}

		let mut CspObject = serde_json::Map::new();

		for (Directive, Value) in &Projection.Csp {
			CspObject.insert(
				Directive.clone(),
				serde_json::Value::String(Value.clone()),
			);
		}

		let (CspErrors, _) = ValidateCsp(
			&serde_json::Value::Object(CspObject),
			&format!("{Label} csp"),
		);

		Result.Errors.extend(CspErrors);

		if Projection.Csp.is_empty() {
			Result.Errors.push(format!("{Label}: projected CSP is empty"));
		}
	}

	if Rendered.Profiles.is_empty() {
		Result
			.Errors
			.push("profile projection: no resolved Land profiles".to_string());
	}

	// --- Artifact freshness and certificate verification (one drift owner) ---
	let Artifacts = Rendered
		.Files
		.iter()
		.map(|(Relative, Text)| {
			Hosted::Derivation::Artifact::New(
				std::path::PathBuf::from(Relative),
				Text.clone(),
			)
		})
		.collect::<Vec<_>>();

	let Scopes = [
		CAPABILITIES_DIR,
		"Element/Mountain/permissions",
		"Element/Mountain/Configuration/Generated/Tauri",
	]
	.iter()
	.map(|Each| (*Each).to_string())
	.collect::<Vec<_>>();

	for Finding in Hosted::Derivation::Drift::Verify_Outputs(
		Root,
		&Artifacts,
		&Scopes,
		"tauri-surface artifact",
		REGENERATE_COMMAND,
	) {
		Result.Errors.push(Finding.Detail);
	}

	if let Some((_, CertificateText)) =
		Rendered.Files.iter().find(|(Path, _)| Path == CERTIFICATE)
	{
		match Hosted::Certificate::Parse(CertificateText) {
			Ok(Fresh) => {
				for Finding in
					crate::Validate::Certificate::Verify_Certificate_With(
						Root,

						CERTIFICATE,

						&Fresh,

						&Certificate_Generator(),

						::Generator::Provenance::Digest::Resolve_Certificate_Row(
							&Fresh,

							Root,
						),
					) {
					Result.Errors.push(Finding.Detail);
				}
			},

			Err(Cause) => {
				Result.Errors.push(format!(
					"{CERTIFICATE}: fresh certificate is invalid ({Cause})"
				));
			},
		}
	}

	// --- CSP across the Tauri config profiles ---
	let Configs = ::ToolsCore::TauriConfig::Configs::Read(Root);

	Result.Errors.extend(Configs.Errors.iter().cloned());

	let BaseConfig = Configs
		.Base
		.clone()
		.unwrap_or(serde_json::Value::Object(serde_json::Map::new()));

	let BaseCsp = Configs.Csp().cloned();

	let MissingCsp = match &BaseCsp {
		Some(serde_json::Value::Null) | None => true,

		Some(_) => false,
	};

	if MissingCsp {
		Result
			.Errors
			.push(format!("{TAURI_CONFIG_BASE}: app.security.csp is missing"));
	} else if let Some(BaseCsp) = &BaseCsp {
		let (Errors, Warnings) = ValidateCsp(BaseCsp, TAURI_CONFIG_BASE);

		Result.Errors.extend(Errors);

		Result.Warnings.extend(Warnings);

		if let Some(DevCsp) = BaseConfig.pointer("/app/security/devCsp") {
			if DevCsp == BaseCsp {
				Result.Warnings.push(format!(
					"{TAURI_CONFIG_BASE}: devCsp duplicates csp exactly; remove devCsp and let dev fall back to csp"
				));
			} else {
				let (Errors, Warnings) =
					ValidateCsp(DevCsp, &format!("{TAURI_CONFIG_BASE} devCsp"));

				Result.Errors.extend(Errors);

				Result.Warnings.extend(Warnings);
			}
		}

		if BaseConfig
			.pointer("/app/security/assetProtocol/enable")
			.and_then(|Each| Each.as_bool())
			== Some(true)
		{
			Result.Warnings.push(format!(
				"{TAURI_CONFIG_BASE}: assetProtocol is enabled; confirm its scope is minimal"
			));
		}

		if BaseConfig
			.pointer("/app/security/dangerousDisableAssetCspModification")
			.and_then(|Each| Each.as_bool())
			== Some(true)
		{
			Result.Warnings.push(format!(
				"{TAURI_CONFIG_BASE}: dangerousDisableAssetCspModification disables Tauri's CSP nonce/hash injection; CSP is static and must stay reviewed"
			));
		}

		let FactPath = Root.join(TAURI_CONFIG_FACT);

		if FactPath.exists() {
			match Store::Upstream::TauriConfig::Read(&FactPath) {
				Ok(Rows) => {
					let mut ByKey: BBTreeMap<String, serde_json::Value> =
						BBTreeMap::new();

					for Row in &Rows {
						ByKey.insert(
							Row.Key.clone(),
							serde_json::Value::String(Row.Value.clone()),
						);
					}

					if let Some(Object) = BaseCsp.as_object() {
						for (Directive, RawValue) in Object {
							let ExpectedValue = match RawValue {
								serde_json::Value::Array(Items) => {
									serde_json::Value::String(
										Items
											.iter()
											.map(|Each| {
												match Each {
													serde_json::Value::String(Text) => {
														Text.clone()
													},

													Other => Other.to_string(),
												}
											})
											.collect::<Vec<_>>()
											.join(" "),
									)
								},

								Other => Other.clone(),
							};

							let FactKey =
								format!("app.security.csp.{Directive}");

							if ByKey.get(&FactKey) != Some(&ExpectedValue) {
								Result.Warnings.push(format!(
										"{TAURI_CONFIG_FACT}: CSP fact \"{FactKey}\" disagrees with {TAURI_CONFIG_BASE}; refresh the Rest tauriConfig fact"
									));
							}
						}
					}

					if Rows
						.iter()
						.any(|Row| Row.Key.starts_with("app.security.devCsp"))
						&& BaseConfig.pointer("/app/security/devCsp").is_none()
					{
						Result.Warnings.push(format!(
								"{TAURI_CONFIG_FACT}: fact still carries app.security.devCsp rows after devCsp was removed from {TAURI_CONFIG_BASE}; refresh the Rest tauriConfig fact"
							));
					}

					Result.TauriConfigFactRows = Some(Rows.len());
				},

				Err(Cause) => {
					Result.Warnings.push(format!(
						"{TAURI_CONFIG_FACT}: cannot cross-check CSP rows ({Cause})"
					));
				},
			}
		}
	}

	for (RelativePath, Config) in [
		(TAURI_CONFIG_PROD, Configs.Prod.as_ref()),
		(TAURI_CONFIG_STORE, Configs.Store.as_ref()),
	] {
		let Some(Config) = Config else {
			continue;
		};

		let Some(Csp) = Config.pointer("/app/security/csp") else {
			continue;
		};

		let (Errors, Warnings) = ValidateCsp(Csp, RelativePath);

		Result.Errors.extend(Errors);

		Result.Warnings.extend(Warnings);

		if BaseCsp.is_some()
			&& !MissingCsp
			&& Csp.is_object()
			&& BaseCsp.as_ref().map(|Each| Each.is_object()).unwrap_or(false)
			&& BaseCsp.as_ref() != Some(Csp)
		{
			Result.Errors.push(format!(
				"{RelativePath}: app.security.csp differs from {TAURI_CONFIG_BASE}; keep one CSP source of truth"
			));
		}
	}

	// --- Static MIME table ---
	let MIMERelative = Rendered
		.Descriptor
		.MIME_Table
		.clone()
		.unwrap_or_else(|| DEFAULT_MIME_TABLE.to_string());

	match Hosted::Scan::File::Text(&Root.join(&MIMERelative)) {
		Ok(Source) => {
			match ParseMIMERows(&Source) {
				Ok(Rows) => {
					for Message in ValidateMIMERows(&Rows) {
						Result
							.Errors
							.push(format!("{MIMERelative}: {Message}"));
					}

					Result.MIMERows = Rows.len();
				},

				Err(Cause) => {
					Result.Errors.push(format!("{MIMERelative}: {Cause}"));
				},
			}
		},

		Err(Cause) => {
			Result.Errors.push(format!("{MIMERelative}: {Cause}"));
		},
	}

	// --- Generated transport manifest presence (owned by Maintain Codegen) ---
	Result.TransportManifest = Root
		.join("Element/Mountain/Configuration/Generated/Transport/Manifest.rs")
		.exists();

	Result
}

use bbtree::unsync::BBTreeMap;
use bbtree::unsync::BBTreeSet;

use crate::Tools::TauriSurface::Command::Features::Fn as CommandsForFeatures;
use crate::Tools::TauriSurface::Constant::Artifact::CapabilitiesDirectory::Const as CAPABILITIES_DIR;
use crate::Tools::TauriSurface::Constant::Artifact::Certificate::Const as CERTIFICATE;
use crate::Tools::TauriSurface::Constant::Artifact::Permissions::Const as PERMISSIONS;
use crate::Tools::TauriSurface::Constant::Artifact::RegenerateCommand::Const as REGENERATE_COMMAND;
use crate::Tools::TauriSurface::Constant::Fact::TauriConfigFact::Const as TAURI_CONFIG_FACT;
use crate::Tools::TauriSurface::Constant::Source::DefaultMimeTable::Const as DEFAULT_MIME_TABLE;
use crate::Tools::TauriSurface::Constant::Source::Descriptor::Const as DESCRIPTOR;
use crate::Tools::TauriSurface::Constant::Source::TauriConfigBase::Const as TAURI_CONFIG_BASE;
use crate::Tools::TauriSurface::Constant::Source::TauriConfigProd::Const as TAURI_CONFIG_PROD;
use crate::Tools::TauriSurface::Constant::Source::TauriConfigStore::Const as TAURI_CONFIG_STORE;
use crate::Tools::TauriSurface::Descriptor::PrimaryPolicy::Fn as PrimaryPolicy;
use crate::Tools::TauriSurface::Manifest::Certificate::Generator::Fn as Certificate_Generator;
use crate::Tools::TauriSurface::Mime::Parse::Fn as ParseMIMERows;
use crate::Tools::TauriSurface::Mime::Validate::Fn as ValidateMIMERows;
use crate::Tools::TauriSurface::Permission::Catalog::Load::Fn as LoadPermissionCatalog;
use crate::Tools::TauriSurface::Permission::Parse::PermissionsTOML::Fn as ParsePermissionsTOML;
use crate::Tools::TauriSurface::Permission::Validate::Fn as ValidateCapabilityPermissions;
use crate::Tools::TauriSurface::Profile::Identifier::Capability::Fn as ProfileCapabilityIdentifier;
use crate::Tools::TauriSurface::Profile::Identifier::Permission::Fn as ProfilePermissionIdentifier;
use crate::Tools::TauriSurface::Profile::Resolve::Surfaces::Fn as DedupeProfileSurfaces;
use crate::Tools::TauriSurface::Surface::Build::Fn as BuildCapability;
use crate::Tools::TauriSurface::Surface::Render::All::Fn as RenderArtifacts;
use crate::Tools::TauriSurface::Validation::Csp::Fn as ValidateCsp;
use crate::Tools::TauriSurface::Validation::Display::Fn as JsDisplay;
use crate::Tools::TauriSurface::Validation::Loopback::Fn as IsLoopbackPattern;
use crate::Tools::TauriSurface::Validation::Result::Struct as Validation;
