//! # StateAuthority::Derive: derive the state-authority matrix from the repository root

/// Derive the state-authority matrix from `Root`.
///
/// # Errors
///
/// Returns a message naming the source when a required fact or file is
/// missing, unparsable or carries no StockRenderer ownership methods.
pub fn Fn(Root: &std::path::Path) -> Result<Output, String> {
	let MainThread_Rows = Store::Derived::Read::Fn(
		&Root.join(Common::Profile::Layout::Build::StoreFile::Const),
		Store::Derived::Kind::DerivedKindEnum::MainThreadProtocol,
	)
	.map_err(|Why| {
		format!(
			"state-authority: MainThreadProtocol derived rows not read: {Why}"
		)
	})?;

	if MainThread_Rows.is_empty() {
		return Err(
			"state-authority: no derived MainThreadProtocol rows; run Maintain Codegen MainThreadProtocol first"
				.to_string(),
		);
	}

	let SkyBridge = Read(Root, SkyBridgePath)?;

	let SkyEventSource = Read(Root, SkyEventPath)?;

	let SkyBridgePolicy = Read(Root, SkyBridgePolicyPath)?;

	let AdapterPolicy = ParseAdapterPolicy(&SkyBridgePolicy)?;

	let Statusbar =
		Read(Root, &format!("{BridgeDirectory}/InstallStatusbar.ts"))?;

	let Diagnostics =
		Read(Root, &format!("{BridgeDirectory}/InstallDiagnostics.ts"))?;

	let Decorations = Read(
		Root,
		&format!("{BridgeDirectory}/InstallTasksAndDecorations.ts"),
	)?;

	let Terminal = Read(Root, ProgressTerminalWorkSpacePath)?;

	let LanguageFeatures = Read(Root, LanguageFeaturesPath)?;

	let InlineCompletions =
		Read(Root, &format!("{BridgeDirectory}/InstallInlineCompletions.ts"))?;

	let Services = ::CodegenServices::Services::Record::Manifest::Fn::Fn();

	let EventByChannel = ParseEventNames(&SkyEventSource);

	let DomMirrors = DeriveDomMirrorTable(&SkyBridge);

	let StatusbarRegistrations = NormalizeChannels(
		ScanRegistrations(&Statusbar, &AdapterPolicy.Channels)?,
		&EventByChannel,
	);

	let DiagnosticsRegistrations = NormalizeChannels(
		ScanRegistrations(&Diagnostics, &AdapterPolicy.Channels)?,
		&EventByChannel,
	);

	let StatusbarChannels = DeriveChannels(&StatusbarRegistrations);

	let DiagnosticsChannels = DeriveChannels(&DiagnosticsRegistrations);

	let StatusbarEntryChannels = [
		"sky://statusbar/update",
		"sky://statusbar/set-entry",
		"sky://statusbar/dispose",
		"sky://statusbar/dispose-entry",
	];

	let StatusbarNoOp = StatusbarEntryChannels.iter().all(|Channel| {
		HasRegistration(&StatusbarRegistrations, Channel, "IgnoreOwnedEntry")
	});

	let RemovedSymbols = [
		"StatusbarAccessors",
		"StatusbarGate",
		"ApplyEntry",
		"BuildEntry",
		"NormalizeColor",
		"AlignmentToNumber",
		"SetOrUpdateEntry =",
	]
	.iter()
	.map(|Symbol| {
		RemovedSymbol {
			Symbol: (*Symbol).to_string(),

			Absent: !Statusbar.contains(*Symbol),
		}
	})
	.collect::<Vec<RemovedSymbol>>();

	let LanguageMethods =
		StockMethods(&MainThread_Rows, "MainThreadLanguageFeaturesShape");

	let DiagnosticsMethods =
		StockMethods(&MainThread_Rows, "MainThreadDiagnosticsShape");

	let DecorationMethods =
		StockMethods(&MainThread_Rows, "MainThreadDecorationsShape");

	if LanguageMethods.is_empty()
		|| DiagnosticsMethods.is_empty()
		|| DecorationMethods.is_empty()
	{
		return Err(format!(
			"state-authority: {MainThreadProtocolRows} has no StockRenderer rows for a required shape"
		));
	}

	let DiagnosticGate =
		GateFactOf(&Diagnostics, "NativeExtensionHostOwnsDiagnostics");

	let DiagnosticTaskOwner =
		DeriveConstant(&Diagnostics, "IsMountainTaskOwner");

	let StatusbarGate = GateFact {
		Symbol: "IgnoreOwnedEntry".to_string(),

		Expression: Some("no-op".to_string()),

		Present: StatusbarNoOp,

		NativeRPC: true,
	};

	let LanguageGate = GateFactOf(
		&LanguageFeatures,
		"NativeExtensionHostOwnsLanguageFeatures",
	);

	let InlineGate = GateFactOf(
		&InlineCompletions,
		"NativeExtensionHostOwnsInlineCompletions",
	);

	let TerminalGate = AdapterGateFactOf(&Terminal, &AdapterPolicy.Families);

	let TerminalGateSymbol = TerminalGate.Symbol.clone();

	let mut Domains: Vec<DomainRow> = Vec::new();

	Domains.push(DomainRow {
		Domain:"statusbar.entries".to_string(),

		Authority:"stock-renderer:MainThreadStatusBar (native RPC)".to_string(),

		Services:ServiceFacts(&Services, &["Statusbar"]),

		CocoonOwnership:None,

		Projections:vec![Projection {
			Component:"Sky".to_string(),

			Path:format!("{BridgeDirectory}/InstallStatusbar.ts"),

			Role:"message-only IStatusbarService projection plus no-op entry handlers for the cel:statusbar:* DOM diagnostic relay".to_string(),

			Gate:StatusbarGate,

			TaskOwnerPredicate:None,
		}],

		Channels:StatusbarChannels.clone(),

		DomMirrors:DomMirrorsFor(&StatusbarChannels, &EventByChannel, &DomMirrors),

		RemovedSymbols,

		Mirrors:vec![
			Mirror_Fn(&format!("{BridgeDirectory}/InstallStatusbar.ts"), "StatusbarAccessors map", "deleted"),

			Mirror_Fn(&format!("{BridgeDirectory}/InstallStatusbar.ts"), "StatusbarGate readiness gate", "deleted"),

			Mirror_Fn(&format!("{BridgeDirectory}/InstallStatusbar.ts"), "BuildEntry/NormalizeColor/AlignmentToNumber/ApplyEntry/DisposeEntry", "deleted"),

			Mirror_Fn(&format!("{BridgeDirectory}/InstallStatusbar.ts"), "SetOrUpdateEntry entry write", "deleted (explicit no-op)"),
		],

		InstallSites:Vec::new(),
	});

	Domains.push(DomainRow {
		Domain:"diagnostics.markers".to_string(),

		Authority:"stock-renderer:MainThreadDiagnostics for ext-host owners (native RPC); Mountain-native task owners ($) retained".to_string(),

		Services:ServiceFacts(&Services, &["Markers"]),

		CocoonOwnership:Some(CocoonFact(
			"MainThreadDiagnosticsShape",

			"StockRendererDiagnosticsMethods",

			DiagnosticsMethods.clone(),
		)),

		Projections:vec![Projection {
			Component:"Sky".to_string(),

			Path:format!("{BridgeDirectory}/InstallDiagnostics.ts"),

			Role:"Mountain-origin IMarkerService projection; ext-host-shaped owners skipped under native RPC; $-prefixed task owners still mirrored".to_string(),

			Gate:DiagnosticGate,

			TaskOwnerPredicate:DiagnosticTaskOwner,
		}],

		Channels:DiagnosticsChannels.clone(),

		DomMirrors:DomMirrorsFor(&DiagnosticsChannels, &EventByChannel, &DomMirrors),

		RemovedSymbols:Vec::new(),

		Mirrors:vec![Mirror_Fn(&format!("{BridgeDirectory}/InstallDiagnostics.ts"), "Markers.changeOne mirror for ext-host owners", "disabled when NativeExtensionHostOwnsDiagnostics and owner is not $-prefixed")],

		InstallSites:Vec::new(),
	});

	Domains.push(DomainRow {
		Domain:"decorations.providers".to_string(),

		Authority:"stock-renderer:MainThreadDecorations (native RPC)".to_string(),

		Services:ServiceFacts(&Services, &["Decorations"]),

		CocoonOwnership:Some(CocoonFact(
			"MainThreadDecorationsShape",

			"StockRendererDecorationsMethods",

			DecorationMethods.clone(),
		)),

		Projections:vec![Projection {
			Component:"Sky".to_string(),

			Path:format!("{BridgeDirectory}/InstallTasksAndDecorations.ts"),

			Role:"task/decoration/output DOM relays; IDecorationsService provider registration skipped under native RPC".to_string(),

			Gate:GateFactOf(&Decorations, "NativeExtensionHostOwnsDecorations"),

			TaskOwnerPredicate:None,
		}],

		Channels:Vec::new(),

		DomMirrors:Vec::new(),

		RemovedSymbols:Vec::new(),

		Mirrors:vec![Mirror_Fn(&format!("{BridgeDirectory}/InstallTasksAndDecorations.ts"), "IDecorationsService.registerDecorationsProvider provider", "gated by NativeExtensionHostOwnsDecorations (yielded by earlier Sky lane)")],

		InstallSites:Vec::new(),
	});

	Domains.push(DomainRow {
		Domain:"language.providers".to_string(),

		Authority:"stock-renderer:MainThreadLanguageFeatures (native RPC)".to_string(),

		Services:ServiceFacts(&Services, &["LanguageFeatures"]),

		CocoonOwnership:Some(CocoonFact(
			"MainThreadLanguageFeaturesShape",

			"StockRendererLanguageMethods",

			LanguageMethods.clone(),
		)),

		Projections:vec![
			Projection {
				Component:"Sky".to_string(),

				Path:LanguageFeaturesPath.to_string(),

				Role:"wildcard Monaco language-feature providers; native gate yields to stock MainThreadLanguageFeatures (non-native fallback only)".to_string(),

				Gate:LanguageGate,

				TaskOwnerPredicate:None,
			},

			Projection {
				Component:"Sky".to_string(),

				Path:format!("{BridgeDirectory}/InstallInlineCompletions.ts"),

				Role:"wildcard inline-completions provider; native gate yields to stock MainThreadLanguageFeatures (non-native fallback only)".to_string(),

				Gate:InlineGate,

				TaskOwnerPredicate:None,
			},
		],

		Channels:Vec::new(),

		DomMirrors:Vec::new(),

		RemovedSymbols:Vec::new(),

		Mirrors:vec![
			Mirror_Fn(LanguageFeaturesPath, "wildcard ILanguageFeaturesService provider registrations", "gated by NativeExtensionHostOwnsLanguageFeatures (stock MainThreadLanguageFeatures owns native RPC)"),

			Mirror_Fn(&format!("{BridgeDirectory}/InstallInlineCompletions.ts"), "wildcard inline-completions provider registration", "gated by NativeExtensionHostOwnsInlineCompletions (stock MainThreadLanguageFeatures owns native RPC)"),
		],

		InstallSites:vec![
			InstallSite {
				Path:LanguageFeaturesPath.to_string(),

				Symbol:"InstallLanguageFeatures".to_string(),

				NativeGatePresent:LanguageFeatures.contains("IsNativeExtensionHostRPC")

					|| LanguageFeatures.contains("NativeExtensionHostOwns()"),
			},

			InstallSite {
				Path:format!("{BridgeDirectory}/InstallInlineCompletions.ts"),

				Symbol:"InstallInlineCompletions".to_string(),

				NativeGatePresent:InlineCompletions.contains("IsNativeExtensionHostRPC")

					|| InlineCompletions.contains("NativeExtensionHostOwns()"),
			},
		],
	});

	Domains.push(DomainRow {
		Domain:"terminal.state".to_string(),

		Authority:"stock-renderer:MainThreadTerminalService (native RPC)".to_string(),

		Services:ServiceFacts(&Services, &["Terminal"]),

		CocoonOwnership:None,

		Projections:vec![Projection {
			Component:"Sky".to_string(),

			Path:ProgressTerminalWorkSpacePath.to_string(),

			Role:"DOM terminal relays; ext-host terminal ownership yielded to stock terminal bridge".to_string(),

			Gate:TerminalGate,

			TaskOwnerPredicate:None,
		}],

		Channels:Vec::new(),

		DomMirrors:Vec::new(),

		RemovedSymbols:Vec::new(),

		Mirrors:vec![Mirror_Fn(ProgressTerminalWorkSpacePath, "ext-host terminal state mirror", &format!("gated by {TerminalGateSymbol}() (yielded by earlier Sky lane)"))],

		InstallSites:Vec::new(),
	});

	Domains.push(DomainRow {
		Domain:"configuration.caches".to_string(),

		Authority:"stock-renderer:ConfigurationService read model plus Mountain configuration store for process-side consumers".to_string(),

		Services:ServiceFacts(&Services, &["Configuration"]),

		CocoonOwnership:None,

		Projections:Vec::new(),

		Channels:Vec::new(),

		DomMirrors:Vec::new(),

		RemovedSymbols:Vec::new(),

		Mirrors:vec![Mirror_Fn("Element/Mountain/Configuration", "Mountain configuration cache/store", "report-only: no Sky gate; ownership split is by consumer (renderer read model vs process host)")],

		InstallSites:Vec::new(),
	});

	Domains.push(DomainRow {
		Domain:"extension.registries".to_string(),

		Authority:"cocoon:Context.ExtensionRegistry for extension contributions; stock renderer ExtensionService/ExtensionGalleryService read model; Mountain registry for native command dispatch".to_string(),

		Services:ServiceFacts(&Services, &["Extension"]),

		CocoonOwnership:None,

		Projections:Vec::new(),

		Channels:Vec::new(),

		DomMirrors:Vec::new(),

		RemovedSymbols:Vec::new(),

		Mirrors:vec![
			Mirror_Fn("Element/Cocoon", "Context.ExtensionRegistry", "report-only: authoritative for ext-host contributions; Mountain and renderer registries are read models"),

			Mirror_Fn("Element/Mountain", "extension registry/cache", "report-only: native command dispatch projection"),
		],

		InstallSites:Vec::new(),
	});

	let mut Paths: Vec<String> =
		Inputs.iter().map(|Path| (*Path).to_string()).collect();

	Paths.sort();

	Paths.dedup();

	let mut SourceDigests = BBTreeMap::new();

	for Path in &Paths {
		SourceDigests.insert(Path.clone(), Sha256(&Read(Root, Path)?));
	}

	// The typed MainThreadProtocol rows are derived knowledge, not a file: the
	// producer's content digest of its facts and typed policy is the source
	// digest for that input.
	if let Some(First) = MainThread_Rows.first() {
		SourceDigests.insert(
			MainThreadProtocolRows.to_string(),
			First.Source_Digest.clone(),
		);
	}

	let AllMirrors: Vec<&Mirror> =
		Domains.iter().flat_map(|Row| Row.Mirrors.iter()).collect();

	let Summary = Summary {
		Domains: Domains.len(),

		Deleted: AllMirrors
			.iter()
			.filter(|Row| Row.Status.starts_with("deleted"))
			.count(),

		Gated: AllMirrors
			.iter()
			.filter(|Row| {
				Row.Status.starts_with("gated")
					|| Row.Status.starts_with("disabled")
					|| Row.Status.starts_with("unreachable")
			})
			.count(),

		Pending: AllMirrors
			.iter()
			.filter(|Row| Row.Status.starts_with("pending"))
			.count(),

		ReportOnly: AllMirrors
			.iter()
			.filter(|Row| Row.Status.starts_with("report-only"))
			.count(),

		UpstreamLanguageMethods: LanguageMethods.len(),

		UpstreamDiagnosticsMethods: DiagnosticsMethods.len(),

		UpstreamDecorationMethods: DecorationMethods.len(),
	};

	let mut Output = Output {
		Schema: Schema.to_string(),

		Domain: Domain_ID.to_string(),

		Version: Version.to_string(),

		GeneratedBy: Generator.to_string(),

		Regen: Regen.to_string(),

		DerivedFrom: DerivedFrom {
			UpstreamServices: ServicesPath.to_string(),

			CocoonOwnershipPolicy: MainThreadProtocolRows.to_string(),

			SkyBridgeDirectory: BridgeDirectory.to_string(),
		},

		Summary,

		SourceDigests,

		Domains,

		Digest: String::new(),
	};

	let Bytes = serde_json::to_vec(&Output)
		.map_err(|Cause| format!("state-authority: digest encode: {Cause}"))?;

	Output.Digest = Hosted::Digest::Bytes::Fn(&Bytes);

	Ok(Output)
}

use bbtree::unsync::BBTreeMap;

use crate::Constant::Identity::Domain_ID::Const as Domain_ID;
use crate::Constant::Identity::Generator::Const as Generator;
use crate::Constant::Identity::Regen::Const as Regen;
use crate::Constant::Identity::Schema::Const as Schema;
use crate::Constant::Identity::Version::Const as Version;
use crate::Constant::Inputs::Const as Inputs;
use crate::Constant::Source::BridgeDirectory::Const as BridgeDirectory;
use crate::Constant::Source::LanguageFeaturesPath::Const as LanguageFeaturesPath;
use crate::Constant::Source::MainThreadProtocolRows::Const as MainThreadProtocolRows;
use crate::Constant::Source::ProgressTerminalWorkSpacePath::Const as ProgressTerminalWorkSpacePath;
use crate::Constant::Source::ServicesPath::Const as ServicesPath;
use crate::Constant::Source::SkyBridgePath::Const as SkyBridgePath;
use crate::Constant::Source::SkyBridgePolicyPath::Const as SkyBridgePolicyPath;
use crate::Constant::Source::SkyEventPath::Const as SkyEventPath;
use crate::Model::Entry::InstallSite::Struct::Struct as InstallSite;
use crate::Model::Entry::Mirror::Struct::Struct as Mirror;
use crate::Model::Entry::RemovedSymbol::Struct::Struct as RemovedSymbol;
use crate::Model::Fact::GateFact::Struct::Struct as GateFact;
use crate::Model::Fact::Projection::Struct::Struct as Projection;
use crate::Model::Report::DerivedFrom::Struct::Struct as DerivedFrom;
use crate::Model::Report::DomainRow::Struct::Struct as DomainRow;
use crate::Model::Report::Output::Struct::Struct as Output;
use crate::Model::Report::Summary::Struct::Struct as Summary;
use crate::Support::Event::DeriveDomMirrorTable::Fn as DeriveDomMirrorTable;
use crate::Support::Event::DomMirrorsFor::Fn as DomMirrorsFor;
use crate::Support::Event::ParseEventNames::Fn as ParseEventNames;
use crate::Support::Fact::CocoonFact::Fn as CocoonFact;
use crate::Support::Fact::Mirror::Fn as Mirror_Fn;
use crate::Support::Gate::AdapterGateFactOf::Fn as AdapterGateFactOf;
use crate::Support::Gate::GateFactOf::Fn as GateFactOf;
use crate::Support::Policy::AdapterPolicy::Struct::Struct as AdapterPolicy;
use crate::Support::Policy::ParseAdapterPolicy::Fn as ParseAdapterPolicy;
use crate::Support::Protocol::StockMethods::Fn as StockMethods;
use crate::Support::Registration::DeriveChannels::Fn as DeriveChannels;
use crate::Support::Registration::HasRegistration::Fn as HasRegistration;
use crate::Support::Registration::NormalizeChannels::Fn as NormalizeChannels;
use crate::Support::Registration::ScanRegistrations::Fn as ScanRegistrations;
use crate::Support::Service::ServiceFacts::Fn as ServiceFacts;
use crate::Support::Source::DeriveConstant::Fn as DeriveConstant;
use crate::Support::Source::Read::Fn as Read;
use crate::Support::Source::Sha256::Fn as Sha256;
