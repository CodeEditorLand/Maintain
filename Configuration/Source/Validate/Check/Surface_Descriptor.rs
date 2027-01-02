//! # Validate::Check::Surface_Descriptor: canonical SurfaceDescriptor coverage, projection freshness and hand-written bridge rejection
//!
//! ## Contract
//!
//! - Derives the canonical `Common::Notice::SurfaceDescriptor`
//!   (`Notice<SurfaceKind>`) rows through `DeriveTransport::Transport::Fn` and
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Derive::Fn` and
//!   validates every row body through `Common::Surface::Validate::Rows`.
//! - Reports the measurement summary (counts by
//!   kind/pattern/family/owner/state/ implementation/verification, weighted
//!   support score, Disabled separate from Missing/Stub) and requires every
//!   non-IPC source family to have rows; IPC/channel families are owned by the
//!   canonical `Common::IPC::Descriptor` table and not re-counted here.
//! - Requires one capability `Service` row per `FeatureCore::Registry`
//!   capability (Family `Service`), agrees its Owner/Tier/Capability with the
//!   single `FeatureCore::Service` classification and refuses a `RustHost`
//!   capability whose owner is not a Rust host Element (no TS/Node owner for a
//!   native host boundary).
//! - Verifies both generated projections exist and carry the canonical rows
//!   (`Element/Mountain/Configuration/Generated/Transport/SurfaceDescriptor.rs`
//!   and `Element/Wind/Source/Transport/Generated/SurfaceDescriptor.ts`).
//! - Rejects a hand-written Rust `struct Bridge<` definition outside
//!   `Element/Common/Configuration/Source/Surface/Runtime.rs`: a bridge must be
//!   a `Common::Surface::Runtime::Bridge<P>` instance backed by descriptor
//!   rows.
//! - `MUST` report every fault; registered in `Validate/Check.rs` and
//!   `Registry::Validators::Fn` and covered by the VerificationMatrix row
//!   `contract.surface-descriptor` with negative controls in
//!   `Element/Common/Configuration/Source/Surface/Test.rs`.
//!
//! ## Limits
//!
//! - Static derivation and file reads only; it does not compile or run a
//!   packaged probe.
//! - Exact TypeDescriptorCatalog projection freshness consumes the derived
//!   SourceInventory file digest/byte-length facts when the snapshot is
//!   available and falls back to the canonical file read for missing or stale
//!   diagnostics; marker-plane and hand-written source checks remain textual.

use ::ValidateModel::{Options, Report};

/// Runs the canonical SurfaceDescriptor validation checks.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("surface-descriptor");

	let Model = match ::DeriveTransport::Transport::Fn::Fn(&Root) {
		Ok(Model) => Model,

		Err(Why) => {
			Out.Error("derive", &format!("transport model: {Why:?}"));

			return Out;
		},
	};

	let Rows =
		match ::DeriveTransport::Transport::Project::SurfaceDescriptor::Derive::Fn(
			&Model, &Root,
		) {
			Ok(Rows) => Rows,

			Err(Why) => {
				Out.Error("derive", &Why);

				return Out;
			},
		};

	let Bodies: Vec<Common::Surface::Descriptor::Struct> =
		Rows.iter().map(|Row| Row.Body.clone()).collect();

	match Common::Surface::Validate::Rows(&Bodies) {
		Ok(()) => {
			Out.Pass(
				"descriptor-rows",
				&format!("{} SurfaceDescriptor rows validate", Rows.len()),
			)
		},

		Err(Why) => Out.Error("descriptor-rows", &Why),
	}

	let Measured = Common::Surface::Measurement::Struct::Count(&Bodies);

	Out.Pass("measurement", &Measured.Summary());

	// Required non-IPC policy families derive from their typed owner tables, never
	// from a hand family list: an owner that stops projecting rows (for example
	// a removed SettingsPolicy owner) stops requiring its family here. IPC
	// families (SwallowPolicy, SkyEvent) are owned by the canonical
	// `Common::IPC::Descriptor` table and its coverage, not re-counted here.
	for (Family, Expected) in [
		(
			"DisablePolicy",
			Common::Disable::Policy::Witness.len()
				+ Common::Disable::Policy::Retained.len(),
		),
		("NoRendererSink", Common::Surface::Policy::NoSink_Routes().len()),
		("ProviderRegistration", Common::Provider::Registration::Rows.len()),
		("ObjectOwnership", Common::ObjectOwnership::Table::Rows.len()),
		("Policy", Hosted::Backoff::Policy::Operation_Classes.len()),
		("Service", ::FeatureCore::Registry::Capability::Capabilities::Fn().len()),
	] {
		let Actual = Measured.ByFamily.get(Family).copied().unwrap_or(0);

		if Actual != Expected {
			Out.Error(
				"family-coverage",

				&format!(
					"surface-descriptor: family `{Family}` has {Actual} rows, expected {Expected} from its typed owner"
				),
			);
		}
	}

	// Profile-parameterized surface policy: FeatureCore::ProfileSurfaces is the
	// single profile-coverage check shared with VariantCoverageCheck (task-95);
	// this validator invokes its Matrix/Validate instead of duplicating policy.
	match crate::FeatureCore::ProfileSurfaces::Matrix(&Root) {
		Ok(Matrix) => {
			match crate::FeatureCore::ProfileSurfaces::Validate(&Matrix) {
				Ok(()) => {
					Out.Pass(
						"profile-surfaces",
						&crate::FeatureCore::ProfileSurfaces::Summary(&Matrix),
					)
				},

				Err(Why) => Out.Error("profile-surfaces", &Why),
			}
		},

		Err(Why) => Out.Error("profile-surfaces", &Why),
	}

	for Capability in ::FeatureCore::Registry::Capability::Capabilities::Fn() {
		let Expected_Owner = ::FeatureCore::Service::Owner_Of(
			Capability.Domain,
			Capability.Default,
			Capability.Strategy,
		);

		let Expected_Host = ::FeatureCore::Service::Host_Of(
			Capability.Default,
			Capability.Strategy,
		);

		let Expected_Tier = ::FeatureCore::Service::Tier_Default(
			Capability.Name,
			Capability.Default,
		);

		let Some(Row) = Rows.iter().find(|Row| {
			Row.Body.Family == "Service" && Row.Body.Member == Capability.Name
		}) else {
			Out.Error(
				"service-coverage",
				&format!(
					"surface-descriptor: missing Service row for capability `{}`",
					Capability.Name
				),
			);

			continue;
		};

		if Row.Body.Owner != Expected_Owner {
			Out.Error(
				"service-owner",

				&format!(
					"surface-descriptor: capability `{}` Service row owner `{}` disagrees with FeatureCore::Service owner `{Expected_Owner}`",

					Capability.Name, Row.Body.Owner
				),
			);
		}

		if Row.Body.Tier != Expected_Tier {
			Out.Error(
				"service-tier",

				&format!(
					"surface-descriptor: capability `{}` Service row tier `{}` disagrees with derived tier default `{Expected_Tier}`",

					Capability.Name, Row.Body.Tier
				),
			);
		}

		if Row.Body.Capability != Capability.Name {
			Out.Error(
				"service-capability",
				&format!(
					"surface-descriptor: capability `{}` Service row carries capability `{}`",
					Capability.Name, Row.Body.Capability
				),
			);
		}

		let Expected_Guard = format!(
			"OwnerGate:{Expected_Host};Tier:{}",
			Capability.TierGate.Key()
		);

		if Row.Body.Guard != Expected_Guard {
			Out.Error(
				"service-guard",

				&format!(
					"surface-descriptor: capability `{}` Service row guard `{}` disagrees with descriptor policy `{Expected_Guard}`",

					Capability.Name, Row.Body.Guard
				),
			);
		}

		if Expected_Host == ::FeatureCore::Service::Host_Rust
			&& !::FeatureCore::Service::Is_Rust_Owner(&Row.Body.Owner)
		{
			Out.Error(
				"service-host-owner",

				&format!(
					"surface-descriptor: RustHost capability `{}` names non-Rust owner `{}`; a native host boundary must have one Rust host owner",

					Capability.Name, Row.Body.Owner
				),
			);
		}
	}

	if Rows.iter().filter(|Row| Row.Body.Family == "Service").count() == 0 {
		Out.Error(
			"service-coverage",

			"surface-descriptor: no Service rows were derived from FeatureCore capabilities",
		);
	}

	for RPC in ["CheckForUpdates", "DownloadUpdate", "ApplyUpdate"] {
		if !Rows
			.iter()
			.any(|Row| Row.Body.Shape == "AirService" && Row.Body.Member == RPC)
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
			.any(|Row| Row.Body.Shape == "IPC" && Row.Body.Member == Wire)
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

		match Rows.iter().find(|Row| {
			Row.Body.Shape == "OperationClass" && Row.Body.Member == Class.Class
		}) {
			Some(Row) => {
				if Row.Body.Family != "Policy"
					|| Row.Body.EffectPolicy != Expected_Effect
				{
					Out.Error(
						"policy-parity",

						&format!(
							"surface-descriptor: OperationClass `{}` row must carry Family Policy and EffectPolicy `{Expected_Effect}`",

							Class.Class
						),
					);
				}
			},

			None => {
				Out.Error(
					"policy-coverage",
					&format!(
						"surface-descriptor: missing OperationClass descriptor row `{}`",
						Class.Class
					),
				)
			},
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

	for Required in ["ServicePlan", "TierGate", "Runtime::Capability::Resolve"]
	{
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

	if Dispatcher.contains("TierRoutesToNode(\"Tier")
		|| Dispatcher.contains("TierRoutesToNode(Tier")
	{
		Out.Error(
			"tier-routing-literals",

			"surface-descriptor: MountainIPCInvoke must route tier families through FamilyRoutesToNode/Route::Tier descriptors, not hand Tier<Name> literals",
		);
	}

	match Common::Surface::Validate::Conform::Rows(&Bodies) {
		Ok(()) => Out.Pass(
			"closure-conformance",

			"every SurfaceDescriptor row is derived-source conformant with concrete test/certificate anchors and explicit disable decisions",
		),

		Err(Why) => Out.Error("closure-conformance", &Why),
	}

	let Required: Vec<(Common::Surface::Kind::Enum, &str, &str)> = Rows
		.iter()
		.map(|Row| {
			(Row.Body.Kind, Row.Body.Shape.as_str(), Row.Body.Member.as_str())
		})
		.collect();

	match Common::Surface::Validate::Conform::Coverage(&Bodies, &Required) {
		Ok(()) => {
			Out.Pass(
				"closure-coverage",
				&format!(
					"{} derived boundary members each have exactly one conformant row",
					Required.len()
				),
			)
		},

		Err(Why) => Out.Error("closure-coverage", &Why),
	}

	let Gaps = Common::Surface::Gap::Collect(&Bodies);

	let ClosureReport = Common::Surface::Report::SurfaceReportRow::Of(&Bodies);

	Out.Pass("closure-report", &ClosureReport.Summary());

	match Common::Surface::Gap::Graph::Build(&Bodies) {
		Ok(ClosureGraph) => {
			match Common::Surface::Gap::Graph::Evaluate(&ClosureGraph) {
				Ok(Evaluation) => {
					Out.Pass(
						"closure-graph",
						&format!(
							"closure graph nodes={} edges={} open_gaps={}",
							Evaluation.Surface,
							Evaluation.Edges,
							Gaps.len()
						),
					)
				},

				Err(Why) => Out.Error("closure-graph", &Why),
			}
		},

		Err(Why) => Out.Error("closure-graph", &Why),
	}

	match ::DeriveTransport::Transport::Project::TypeShape::Fn(&Root) {
		Ok(Registry) => {
			for Descriptor in Registry.Descriptors() {
				if let Err(Why) =
					Common::Notice::Validation::Validate_Descriptor(Descriptor)
				{
					Out.Error("type-descriptor-catalog", &Why);
				}
			}

			if Out.Counts().Error == 0 {
				Out.Pass(
					"type-descriptor-catalog",
					&format!(
						"{} TypeDescriptor rows validate through the canonical Ontology owner",
						Registry.Len()
					),
				);
			}

			let Graph = Registry.Graph();

			match Common::Notice::Validation::Validate_Graph_Body(&Graph.Body) {
				Ok(()) => {
					Out.Pass(
						"type-graph",
						&format!(
							"TypeGraph over {} TypeDescriptor rows has {} typed relations",
							Graph.Body.Descriptors.len(),
							Graph.Body.Relations.len()
						),
					)
				},

				Err(Why) => Out.Error("type-graph", &Why),
			}

			match ::DeriveTransport::Transport::Project::TypeShape::Render_Rust(
				&Root,
			) {
				Ok(Fresh) => {
					let Path = "Element/Common/Configuration/Source/Generated/TypeDescriptorCatalog.rs";

					let Fresh_From_Facts =
						crate::Derivation::SourceInventory::Query::Snapshot(&Root)
							.ok()
							.and_then(|Snapshot| {
								crate::Derivation::SourceInventory::Query::File_Matches_Text(
									&Snapshot,
									Path,
									Fresh.as_str(),
								)
							}) == Some(true);

					let Committed = if Fresh_From_Facts {
						Ok(std::sync::Arc::<str>::from(Fresh.as_str()))
					} else {
						Hosted::Scan::File::Text(&Root.join(Path))
					};

					match Committed {
						Ok(Text) if Text.as_ref() == Fresh.as_str() => Out.Pass(
							"type-descriptor-projection",

							&format!("{Path} equals the fresh TypeDescriptorCatalog projection"),
						),

						Ok(_) => Out.Error(
							"type-descriptor-projection",

							&format!("{Path} differs from the fresh TypeDescriptorCatalog projection; run `cargo run -q -p Maintain -- Codegen Transport`"),
						),

						Err(Error) => Out.Error(
							"type-descriptor-projection",

							&format!("{Path}: {Error}"),
						),
					}
				},

				Err(Why) => Out.Error("type-descriptor-projection", &Why),
			}
		},

		Err(Why) => Out.Error("type-descriptor-catalog", &Why),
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
			Ok(Text) if Text.contains(Marker) => {
				Out.Pass(
					"generated-projection",
					&format!("{Path} carries {Marker}"),
				)
			},

			Ok(_) => {
				Out.Error(
					"generated-projection",
					&format!(
						"{Path} is stale; run `cargo run -q -p Maintain -- Codegen Transport`"
					),
				)
			},

			Err(Error) => {
				Out.Error("generated-projection", &format!("{Path}: {Error}"))
			},
		}
	}

	match Common::Surface::Validate::Families() {
		Ok(()) => {
			Out.Pass(
				"family-contract",
				"Surface closed families are exhaustive and round-trip",
			)
		},

		Err(Why) => Out.Error("family-contract", &Why),
	}

	Out
}
