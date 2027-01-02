//! # Test::Performance::Trace::OTLP_Span_And_Offset_Extraction_Reads_Trace_Payloads: concatenated OTLP trace payloads yield span durations and phase offsets for the startup phase rows; missing spans, broken JSON and empty payloads are refused.

/// Concatenated OTLP trace payloads yield span durations and phase offsets for the startup phase rows; missing spans, broken JSON and empty payloads are refused.
#[test]
fn OTLP_Span_And_Offset_Extraction_Reads_Trace_Payloads() {
	let Root = Temporary("otlp");

	let Path = Root.join("otlp.json");

	let Base: u64 = 1_700_000_000_000_000_000;

	let Timestamp =
		|Offset_Millis: u64| (Base + Offset_Millis * 1_000_000).to_string();

	let Phase = |Offset_Millis: u64, Phase_Name: &str, Transition: &str| {
		serde_json::json!({
			"attributes":[
				{"key":Common::Generated::TelemetrySchema::OTelAttributes::LifecyclePhase,"value":{"stringValue":Phase_Name}},
				{"key":Common::Generated::TelemetrySchema::OTelAttributes::LifecycleTransition,"value":{"stringValue":Transition}},
			],
			"endTimeUnixNano":Timestamp(Offset_Millis),
			"name":Common::Generated::TelemetrySchema::Event::MountainLifecyclePhase.ID(),
			"startTimeUnixNano":Timestamp(Offset_Millis),
		})
	};

	let Span = |Name: &str, Start_Millis: u64, End_Millis: u64| {
		serde_json::json!({
			"attributes":[],
			"endTimeUnixNano":Timestamp(End_Millis),
			"name":Name,
			"startTimeUnixNano":Timestamp(Start_Millis),
		})
	};

	let Session_Start =
		Common::Generated::TelemetrySchema::SessionStartName("mountain");

	let Head = serde_json::json!({
		"resourceSpans":[{
			"resource":{"attributes":[]},
			"scopeSpans":[{
				"scope":{"name":"land.mountain"},
				"spans":[
					Phase(0, "boot", "process->boot"),
					Span(&Session_Start, 120, 120),
					Phase(300, "setup", "boot->setup"),
					Span(Common::Generated::TelemetrySchema::Event::LifecycleConfigurationInitialize.ID(), 400, 650),
					Span(Common::Generated::TelemetrySchema::Event::LifecycleExtensionsScan.ID(), 400, 900),
					Span(Common::Generated::TelemetrySchema::Event::LifecycleVineStart.ID(), 950, 1000),
				],
			}],
		}],
	})
	.to_string();

	let Tail = serde_json::json!({
		"resourceSpans":[{
			"scopeSpans":[{
				"spans":[
					Span(Common::Generated::TelemetrySchema::Event::LifecycleAirStart.ID(), 1000, 1010),
					Span(Common::Generated::TelemetrySchema::Event::LifecycleCocoonStart.ID(), 1020, 1200),
					Span(Common::Generated::TelemetrySchema::Event::LifecyclePostSetupComplete.ID(), 300, 1250),
				],
			}],
		}],
	})
	.to_string();

	Hosted::File::Writes::WriteAtomic::Fn(&Path, &format!("{Head}\n{Tail}\n"))
		.expect("write OTLP trace");

	let Collect = |ID: &str| {
		let Row = ::PerformanceCore::Catalog::Find(ID).expect("benchmark row");

		LibraryMaintain::Performance::Trace::Collect(&Root, Row, Some(&Path))
	};

	assert_eq!(Collect("startup.phase.prelude").expect("prelude"), vec![120]);

	assert_eq!(Collect("startup.phase.setup").expect("setup"), vec![180]);

	assert_eq!(
		Collect("startup.phase.configuration-initialize")
			.expect("configuration"),
		vec![250]
	);

	assert_eq!(
		Collect("startup.phase.extensions-scan.cache-hit")
			.expect("cache hit scan"),
		vec![500]
	);

	assert_eq!(
		Collect("startup.phase.extensions-scan.live").expect("live scan"),
		vec![500]
	);

	assert_eq!(Collect("startup.phase.vine-start").expect("vine"), vec![50]);

	assert_eq!(Collect("startup.phase.air-start").expect("air"), vec![10]);

	assert_eq!(
		Collect("startup.phase.cocoon-start").expect("cocoon"),
		vec![180]
	);

	assert_eq!(
		Collect("startup.phase.post-setup").expect("post-setup"),
		vec![950]
	);

	let Cocoon_Row =
		::PerformanceCore::Catalog::Find("startup.phase.cocoon-start")
			.expect("cocoon benchmark");

	let Partial = Root.join("partial.json");

	Hosted::File::Writes::WriteAtomic::Fn(&Partial, &Head)
		.expect("write partial trace");

	assert!(
		LibraryMaintain::Performance::Trace::Collect(
			&Root,
			Cocoon_Row,
			Some(&Partial)
		)
		.is_err()
	);

	let Broken = Root.join("broken.json");

	Hosted::File::Writes::WriteAtomic::Fn(&Broken, "{\"resourceSpans\":")
		.expect("write broken trace");

	assert!(
		LibraryMaintain::Performance::Trace::Collect(
			&Root,
			Cocoon_Row,
			Some(&Broken)
		)
		.is_err()
	);

	let Empty = Root.join("empty.json");

	Hosted::File::Writes::WriteAtomic::Fn(&Empty, "{\"resourceSpans\":[]}")
		.expect("write empty trace");

	assert!(
		LibraryMaintain::Performance::Trace::Collect(
			&Root,
			Cocoon_Row,
			Some(&Empty)
		)
		.is_err()
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use crate::Support::Temporary::Fn as Temporary;
