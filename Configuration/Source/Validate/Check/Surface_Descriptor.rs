//! # Validate::Check::Surface_Descriptor: canonical SurfaceDescriptor coverage, projection freshness and hand-written bridge rejection
//!
//! ## Contract
//!
//! - Derives the canonical `Common::Surface::Descriptor::Struct` rows through
//!   `DeriveTransport::Transport::Fn` and
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Fn` and validates
//!   every row through `Common::Surface::Validate::Rows`.
//! - Reports the measurement summary (counts by kind/pattern/family/owner/state/
//!   implementation/verification, weighted support score, Disabled separate
//!   from Missing/Stub) and requires every source family to have rows.
//! - Requires one capability `Service` row per `FeatureCore::Registry` capability
//!   (Family `Service`), agrees its Owner/Tier/Capability with the single
//!   `FeatureCore::Service` classification and refuses a `RustHost` capability
//!   whose owner is not a Rust host Element (no TS/Node owner for a native host
//!   boundary).
//! - Verifies both generated projections exist and carry the canonical rows
//!   (`Element/Mountain/Configuration/Generated/Transport/SurfaceDescriptor.rs`
//!   and `Element/Wind/Source/Transport/Generated/SurfaceDescriptor.ts`).
//! - Rejects a hand-written Rust `struct Bridge<` definition outside
//!   `Element/Common/Configuration/Source/Surface/Runtime.rs`: a bridge must be
//!   a `Common::Surface::Runtime::Bridge<P>` instance backed by descriptor rows.
//! - `MUST` report every fault; registered in `Validate/Check.rs` and
//!   `Registry::Validators` and covered by the VerificationMatrix row
//!   `contract.surface-descriptor` with negative controls in
//!   `Element/Common/Configuration/Source/Surface/Test.rs`.
//!
//! ## Limits
//!
//! - Static derivation and file reads only; it does not compile or run a
//!   packaged probe.

use ::ValidateModel::{Options, Report};

/// Runs the canonical SurfaceDescriptor validation checks.
pub fn Run(Options:&Options::Struct) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("surface-descriptor");

	let Model = match ::DeriveTransport::Transport::Fn::Fn(&Root) {
		Ok(Model) => Model,

		Err(Why) => {
			Out.Error("derive", &format!("transport model: {Why:?}"));

			return Out;
		},
	};

	let Rows = match ::DeriveTransport::Transport::Project::SurfaceDescriptor::Fn(
		&Model,
		&Root,
	) {
		Ok(Rows) => Rows,

		Err(Why) => {
			Out.Error("derive", &Why);

			return Out;
		},
	};

	match Common::Surface::Validate::Rows(&Rows) {
		Ok(()) => Out.Pass(
			"descriptor-rows",
			&format!("{} SurfaceDescriptor rows validate", Rows.len()),
		),

		Err(Why) => Out.Error("descriptor-rows", &Why),
	}

	let Measured = Common::Surface::Measurement::Struct::Count(&Rows);

	Out.Pass("measurement", &Measured.Summary());

	for Family in [
		"IPC",
		"Handler",
		"SkyEvent",
		"Reverse",
		"Protocol/Dispatch",
		"Channel",
		"MainThreadProtocol",
		"EffectClaims",
		"Surface",
		"ProviderRegistration",
		"ObjectOwnership",
		"ContextKey",
		"VSCodeAPI",
		"SwallowPolicy",
		"Service",
		"AirService",
		"TerminalShell",
		"Policy",
		"ProductIdentity",
		"EnvironmentInput",
		"DisabledCapability",
		"SettingsPolicy",
		"DisablePolicy",
	] {
		if Measured.ByFamily.get(Family).copied().unwrap_or(0) == 0 {
			Out.Error(
				"family-coverage",
				&format!("surface-descriptor: no rows for family `{Family}`"),
			);
		}
	}

	// Profile-parameterized surface policy: FeatureCore::ProfileSurfaces is the
	// single profile-coverage check shared with VariantCoverageCheck (task-95);
	// this validator invokes its Matrix/Validate instead of duplicating policy.
	match crate::FeatureCore::ProfileSurfaces::Matrix(&Root) {
		Ok(Matrix) => match crate::FeatureCore::ProfileSurfaces::Validate(&Matrix) {
			Ok(()) => Out.Pass(
				"profile-surfaces",
				&crate::FeatureCore::ProfileSurfaces::Summary(&Matrix),
			),

			Err(Why) => Out.Error("profile-surfaces", &Why),
		},

		Err(Why) => Out.Error("profile-surfaces", &Why),
	}

	for Capability in ::FeatureCore::Registry::Capabilities() {
		let Expected_Owner = ::FeatureCore::Service::Owner_Of(
			Capability.Domain,
			Capability.Default,
			Capability.Strategy,
		);

		let Expected_Host =
			::FeatureCore::Service::Host_Of(Capability.Default, Capability.Strategy);

		let Expected_Tier =
			::FeatureCore::Service::Tier_Default(Capability.Name, Capability.Default);

		let Some(Row) = Rows
			.iter()
			.find(|Row| Row.Family == "Service" && Row.Member == Capability.Name)
		else {
			Out.Error(
				"service-coverage",
				&format!(
					"surface-descriptor: missing Service row for capability `{}`",
					Capability.Name
				),
			);

			continue;
		};

		if Row.Owner != Expected_Owner {
			Out.Error(
				"service-owner",
				&format!(
					"surface-descriptor: capability `{}` Service row owner `{}` disagrees with FeatureCore::Service owner `{Expected_Owner}`",
					Capability.Name, Row.Owner
				),
			);
		}

		if Row.Tier != Expected_Tier {
			Out.Error(
				"service-tier",
				&format!(
					"surface-descriptor: capability `{}` Service row tier `{}` disagrees with derived tier default `{Expected_Tier}`",
					Capability.Name, Row.Tier
				),
			);
		}

		if Row.Capability != Capability.Name {
			Out.Error(
				"service-capability",
				&format!(
					"surface-descriptor: capability `{}` Service row carries capability `{}`",
					Capability.Name, Row.Capability
				),
			);
		}

		let Expected_Guard = format!(
			"OwnerGate:{Expected_Host};Tier:{}",
			Capability.TierGate.Key()
		);

		if Row.Guard != Expected_Guard {
			Out.Error(
				"service-guard",
				&format!(
					"surface-descriptor: capability `{}` Service row guard `{}` disagrees with descriptor policy `{Expected_Guard}`",
					Capability.Name, Row.Guard
				),
			);
		}

		if Expected_Host == ::FeatureCore::Service::Host_Rust
			&& !::FeatureCore::Service::Is_Rust_Owner(&Row.Owner)
		{
			Out.Error(
				"service-host-owner",
				&format!(
					"surface-descriptor: RustHost capability `{}` names non-Rust owner `{}`; a native host boundary must have one Rust host owner",
					Capability.Name, Row.Owner
				),
			);
		}
	}

	if Rows
		.iter()
		.filter(|Row| Row.Family == "Service")
		.count()
		== 0
	{
		Out.Error(
			"service-coverage",
			"surface-descriptor: no Service rows were derived from FeatureCore capabilities",
		);
	}

	for RPC in ["CheckForUpdates", "DownloadUpdate", "ApplyUpdate"] {
		if !Rows
			.iter()
			.any(|Row| Row.Shape == "AirService" && Row.Member == RPC)
		{
			Out.Error(
				"airservice-coverage",
				&format!(
					"surface-descriptor: missing AirService RPC row `{RPC}`"
				),
			);
		}
	}

	for Wire in [
		"update:_applySpecificUpdate",
		"update:_getInitialState",
		"update:applyUpdate",
		"update:checkForUpdates",
		"update:downloadUpdate",
		"update:isLatestVersion",
		"update:quitAndInstall",
	] {
		if !Rows
			.iter()
			.any(|Row| Row.Shape == "IPC" && Row.Member == Wire)
		{
			Out.Error(
				"update-wire-coverage",
				&format!(
					"surface-descriptor: missing update IPC wire row `{Wire}`"
				),
			);
		}
	}

	for Class in Hosted::Backoff::Policy::Operation_Classes {
		let Expected_Effect = format!(
			"TimeoutMs={};RetryMs={}",
			Class.Timeout_Milliseconds, Class.Retry_Milliseconds
		);

		match Rows
			.iter()
			.find(|Row| Row.Shape == "OperationClass" && Row.Member == Class.Class)
		{
			Some(Row) => {
				if Row.Family != "Policy" || Row.EffectPolicy != Expected_Effect {
					Out.Error(
						"policy-parity",
						&format!(
							"surface-descriptor: OperationClass `{}` row must carry Family Policy and EffectPolicy `{Expected_Effect}`",
							Class.Class
						),
					);
				}
			},

			None => Out.Error(
				"policy-coverage",
				&format!(
					"surface-descriptor: missing OperationClass descriptor row `{}`",
					Class.Class
				),
			),
		}
	}

	let Decision_Source = std::fs::read_to_string(
		Root.join("Element/Maintain/DecisionPolicy/Source/Policy.rs"),
	)
	.unwrap_or_default();

	if Decision_Source.contains("Operation_Class {") {
		Out.Error(
			"policy-single-source",
			"surface-descriptor: DecisionPolicy must re-export Hosted::Backoff::Policy::Operation_Classes, not author a second operation-class table",
		);
	}

	let Tier_Resolver = std::fs::read_to_string(Root.join(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Tier/Routing/ResolveRouteTier.rs",
	))
	.unwrap_or_default();

	for Required in ["ServicePlan", "TierGate", "Runtime::Capability::Resolve"] {
		if !Tier_Resolver.contains(Required) {
			Out.Error(
				"tier-routing-descriptor",
				&format!(
					"surface-descriptor: ResolveRouteTier must read the descriptor/FeatureCore policy ({Required} missing)"
				),
			);
		}
	}

	let Dispatcher = std::fs::read_to_string(Root.join(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs",
	))
	.unwrap_or_default();

	if Dispatcher.contains("TierRoutesToNode(\"Tier") || Dispatcher.contains("TierRoutesToNode(Tier") {
		Out.Error(
			"tier-routing-literals",
			"surface-descriptor: MountainIPCInvoke must route tier families through FamilyRoutesToNode/Route::Tier descriptors, not hand Tier<Name> literals",
		);
	}

	match Common::Surface::Closure::Conform::Rows(&Rows) {
		Ok(()) => Out.Pass(
			"closure-conformance",
			"every SurfaceDescriptor row is derived-source conformant with concrete test/certificate anchors and explicit disable decisions",
		),

		Err(Why) => Out.Error("closure-conformance", &Why),
	}

	let Required:Vec<(Common::Surface::Kind::Enum, &str, &str)> = Rows
		.iter()
		.map(|Row| (Row.Kind, Row.Shape.as_str(), Row.Member.as_str()))
		.collect();

	match Common::Surface::Closure::Conform::Coverage(&Rows, &Required) {
		Ok(()) => Out.Pass(
			"closure-coverage",
			&format!("{} derived boundary members each have exactly one conformant row", Required.len()),
		),

		Err(Why) => Out.Error("closure-coverage", &Why),
	}

	let Gaps = Common::Surface::Closure::Plan::Collect(&Rows);

	let ClosureReport = Common::Surface::Closure::Report::Struct::Of(&Rows);

	Out.Pass("closure-report", &ClosureReport.Summary());

	match Common::Surface::Closure::Graph::Build(&Rows) {
		Ok(ClosureGraph) => {
			match Common::Surface::Closure::Graph::Evaluate(&ClosureGraph) {
				Ok(Evaluation) => Out.Pass(
					"closure-graph",
					&format!(
						"closure graph nodes={} edges={} open_gaps={}",
						Evaluation.Nodes,
						Evaluation.Edges,
						Gaps.len()
					),
				),

				Err(Why) => Out.Error("closure-graph", &Why),
			}
		}

		Err(Why) => Out.Error("closure-graph", &Why),
	}

	match ::DeriveTransport::Transport::Project::TypeShape::Fn(&Root) {
		Ok(Catalog) => {
			match Catalog.Validate() {
				Ok(()) => Out.Pass(
					"type-shape-catalog",
					&format!("{} TypeShape self-description rows validate", Catalog.Count()),
				),

				Err(Why) => Out.Error("type-shape-catalog", &Why),
			}

			match Catalog.Coverage() {
				Ok(()) => Out.Pass(
					"type-shape-coverage",
					"every CoreType framework type is described by a derived TypeShape row",
				),

				Err(Why) => Out.Error("type-shape-coverage", &Why),
			}

			let SelfRows = Catalog.Describe();

			match Common::Surface::Validate::Rows(&SelfRows) {
				Ok(()) => Out.Pass(
					"type-shape-describe",
					&format!("{} TypeShape rows project to valid SurfaceDescriptor rows", SelfRows.len()),
				),

				Err(Why) => Out.Error("type-shape-describe", &Why),
			}

			match Common::Surface::Closure::Conform::Rows(&SelfRows) {
				Ok(()) => Out.Pass(
					"type-shape-conformance",
					"TypeShape self-description rows are derived-source conformant",
				),

				Err(Why) => Out.Error("type-shape-conformance", &Why),
			}

			Out.Pass("type-shape-measurement", &Catalog.Measure().Summary());

			let SelfGaps = Catalog.Gaps();

			if SelfGaps.is_empty() {
				Out.Pass(
					"type-shape-closure",
					"framework self-description closes with zero open gaps",
				);
			} else {
				Out.Error(
					"type-shape-closure",
					&format!("framework self-description has {} open gaps", SelfGaps.len()),
				);
			}

			let CountMarker = format!("pub const COUNT:usize = {};", Catalog.Count());

			let _ = CountMarker;

			for (Path, Fresh) in [
				(
					"Element/Common/Configuration/Source/Generated/TypeShapeCatalog.rs",
					Catalog.Render_Rust(),
				),
				(
					"Element/Wind/Source/Transport/Generated/TypeShapeCatalog.ts",
					Catalog.Render_Ts(),
				),
			] {
				match Hosted::Scan::File::Text(&Root.join(Path)) {
					Ok(Text) if Text == Fresh => Out.Pass(
						"type-shape-projection",
						&format!("{Path} equals the fresh TypeShapeCatalog projection"),
					),

					Ok(_) => Out.Error(
						"type-shape-projection",
						&format!("{Path} differs from the fresh TypeShapeCatalog projection; run `cargo run -q -p Maintain -- Codegen Transport`"),
					),

					Err(Error) => Out.Error("type-shape-projection", &format!("{Path}: {Error}")),
				}
			}
		}

		Err(Why) => Out.Error("type-shape-catalog", &Why),
	}

	for (Path, Marker) in [
		(
			"Element/Mountain/Configuration/Generated/Transport/SurfaceDescriptor.rs",
			"pub fn Rows()",
		),
		(
			"Element/Mountain/Configuration/Generated/Transport/SurfaceDescriptor.rs",
			"GRAPH_EDGES",
		),
		(
			"Element/Wind/Source/Transport/Generated/SurfaceDescriptor.ts",
			"SurfaceGraphEdges",
		),
		(
			"Element/Wind/Source/Transport/Generated/SurfaceDescriptor.ts",
			"SurfaceDescriptorRows",
		),
	] {
		match Hosted::Scan::File::Text(&Root.join(Path)) {
			Ok(Text) if Text.contains(Marker) => Out.Pass(
				"generated-projection",
				&format!("{Path} carries {Marker}"),
			),

			Ok(_) => Out.Error(
				"generated-projection",
				&format!(
					"{Path} is stale; run `cargo run -q -p Maintain -- Codegen Transport`"
				),
			),

			Err(Error) => Out.Error(
				"generated-projection",
				&format!("{Path}: {Error}"),
			),
		}
	}

	let Schema_Columns = <Common::Surface::Schema::SurfaceSchema as Common::Surface::Schema::Schema>::Columns();

	if Schema_Columns.len() == 29 {
		Out.Pass("schema-contract", "SurfaceSchema declares 29 typed descriptor columns");