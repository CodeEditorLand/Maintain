//! # Test::Performance::Catalog::Startup_Phase_Rows_Pin_Generated_Telemetry_Names: every OTLP span name and lifecycle phase literal in the catalog matches the generated TelemetrySchema owner.

/// Every OTLP span name and lifecycle phase literal in the catalog matches the generated TelemetrySchema owner.
#[test]
fn Startup_Phase_Rows_Pin_Generated_Telemetry_Names() {
	use bbtree::unsync::BBTreeMap;
	use ::PerformanceCore::{
		Catalog,
		Model::{Extract, OTLP_Point},
	};

	let Span_Event = |ID: &str| {
		match Catalog::Find(ID).expect("row").Extract {
			Extract::OTLP_Span { Event } => Event,

			_ => panic!("{ID} must extract an OTLP span"),
		}
	};

	assert_eq!(
		Span_Event("startup.phase.configuration-initialize"),

		Common::Generated::TelemetrySchema::Event::LifecycleConfigurationInitialize
	);

	assert_eq!(
		Span_Event("startup.phase.extensions-scan.cache-hit"),
		Common::Generated::TelemetrySchema::Event::LifecycleExtensionsScan
	);

	assert_eq!(
		Span_Event("startup.phase.extensions-scan.live"),
		Common::Generated::TelemetrySchema::Event::LifecycleExtensionsScan
	);

	assert_eq!(
		Span_Event("startup.phase.vine-start"),
		Common::Generated::TelemetrySchema::Event::LifecycleVineStart
	);

	assert_eq!(
		Span_Event("startup.phase.air-start"),
		Common::Generated::TelemetrySchema::Event::LifecycleAirStart
	);

	assert_eq!(
		Span_Event("startup.phase.cocoon-start"),
		Common::Generated::TelemetrySchema::Event::LifecycleCocoonStart
	);

	assert_eq!(
		Span_Event("startup.phase.post-setup"),
		Common::Generated::TelemetrySchema::Event::LifecyclePostSetupComplete
	);

	assert_eq!(
		Common::Generated::TelemetrySchema::Event::MountainLifecyclePhase.ID(),
		"mountain:lifecycle:phase"
	);

	let Session_Start =
		Common::Generated::TelemetrySchema::SessionStartName("mountain");

	let Offset = |ID: &str| {
		match Catalog::Find(ID).expect("row").Extract {
			Extract::OTLP_Offset { From, To } => (From, To),

			_ => panic!("{ID} must extract an OTLP offset"),
		}
	};

	let Prelude = Offset("startup.phase.prelude");

	assert_eq!(Prelude.0, OTLP_Point::Lifecycle_Phase("boot"));

	assert_eq!(Prelude.1, OTLP_Point::Session_Start);

	let Setup = Offset("startup.phase.setup");

	assert_eq!(Setup.0, OTLP_Point::Session_Start);

	assert_eq!(Setup.1, OTLP_Point::Lifecycle_Phase("setup"));

	assert_eq!(OTLP_Point::Session_Start.Label(), Session_Start);
}
