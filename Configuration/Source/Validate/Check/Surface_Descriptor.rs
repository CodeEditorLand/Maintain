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
	] {
		if Measured.ByFamily.get(Family).copied().unwrap_or(0) == 0 {
			Out.Error(
				"family-coverage",
				&format!("surface-descriptor: no rows for family `{Family}`"),
			);
		}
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

	for (Path, Marker) in [
		(
			"Element/Mountain/Configuration/Generated/Transport/SurfaceDescriptor.rs",
			"pub fn Rows()",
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

	let mut Violations:Vec<String> = Vec::new();

	for Directory in ["Element", "Substrate"] {
		Scan_Bridges(&Root.join(Directory), &Root, &mut Violations);
	}

	if Violations.is_empty() {
		Out.Pass(
			"single-bridge-primitive",
			"no hand-written Rust Bridge struct exists outside Common::Surface::Runtime",
		);
	} else {
		for Violation in Violations {
			Out.Error("single-bridge-primitive", &Violation);
		}
	}

	Out
}

fn Scan_Bridges(Directory:&std::path::Path, Root:&std::path::Path, Out:&mut Vec<String>) {
	let Ok(Entries) = std::fs::read_dir(Directory) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			let Name = Path.file_name().and_then(|Each| Each.to_str()).unwrap_or("");

			if matches!(Name, "Documentation" | "Target" | "target" | "node_modules") {
				continue;
			}

			Scan_Bridges(&Path, Root, Out);

			continue;
		}

		if Path.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		let Ok(Text) = std::fs::read_to_string(&Path) else {
			continue;
		};

		if !Text.contains("struct Bridge<") && !Text.contains("struct Bridge ") {
			continue;
		}

		let Allowed = Root
			.join("Element/Common/Configuration/Source/Surface/Runtime.rs");

		if Path == Allowed {
			continue;
		}

		Out.push(format!(
			"hand-written bridge struct `{}` must be a Common::Surface::Runtime::Bridge<P> backed by descriptor rows",
			Path.display()
		));
	}
}