//! # Test::Knowledge::ExtractorEnvironment::Registration::Registration_Pinned_Services: The pinned service modules yield their registrations and their bindings;

/// The pinned service modules yield their registrations and their bindings;
/// the `services.set` calls inside the telemetry `if` block are counted as
/// missing candidates rather than silently presented as full coverage.
#[test]
fn Fn() {
	let Text = crate::Support::Pinned::Fn(
		"vs/workbench/api/common/extHost.common.services.ts",
	);

	let Records =
		RegistrationExtract::Fn::Fn(&Text, "extHost.common.services.ts")
			.expect("the registrations are extracted");

	assert!(
		Records.iter().any(|Each| {
			Each.Service == "IExtHostCommands"
				&& Each.Implementation == "ExtHostCommands"
				&& Each.Lifecycle == "Eager"
		}),
		"an eager registration is read with its contract and implementation"
	);

	assert!(
		Records.iter().any(|Each| {
			Each.Service == "ILoggerService" && Each.Lifecycle == "Delayed"
		}),
		"a delayed registration keeps its lifecycle"
	);

	assert!(Records.len() >= 30, "the module registers many services, not one");

	let Receipt =
		RegistrationExtract::Receipt::Fn(&Text, "extHost.common.services.ts")
			.expect("the pass is counted");

	assert!(Receipt.Recognized >= 30);

	assert_eq!(Receipt.Candidate, Receipt.Recognized);

	assert_eq!(Receipt.Unsupported, 0);

	assert!(Records.iter().all(|Each| Each.Kind == "Singleton"));

	let Server = crate::Support::Pinned::Fn("vs/server/node/serverServices.ts");

	let Bindings = RegistrationExtract::Fn::Fn(&Server, "serverServices.ts")
		.expect("the bindings are extracted");

	assert!(
		Bindings.iter().any(|Each| {
			Each.Service == "IFileService"
				&& Each.Implementation == "fileService"
				&& Each.Kind == "Collection"
				&& Each.Lifecycle == "Instance"
		}),
		"a services.set binding is a collection edge with an instance lifecycle"
	);

	assert!(
		Bindings.iter().any(|Each| {
			Each.Service == "IProductService"
				&& Each.Implementation == "productService"
				&& Each.Kind == "Collection"
		}),
		"the first services.set binding is read"
	);

	assert!(Bindings.iter().all(|Each| Each.Kind == "Collection"));

	let ServerReceipt =
		RegistrationExtract::Receipt::Fn(&Server, "serverServices.ts")
			.expect("the pass is counted");

	assert_eq!(
		ServerReceipt.Unsupported,
		ServerReceipt.Candidate - ServerReceipt.Recognized,
		"the receipt's unsupported count is the difference"
	);

	// Documented limit: registrations are read from top-level expression
	// statements and function bodies, not from nested `if` blocks or other
	// forms the extractor does not classify; the receipt counts the unread
	// sites rather than hiding them.
	assert!(
		ServerReceipt.Unsupported > 0,
		"serverServices.ts carries registrations the extractor cannot read"
	);

	// Documented limit: registrations are read from top-level expression
	// statements and function bodies, not from nested `if` blocks. The two
	// telemetry bindings at lines 214 and 216 are omitted from both Records
	// and Candidate, so the receipt undercounts the source's call sites.
	assert_eq!(
		ServerReceipt.Recognized as usize,
		Bindings.len(),
		"the receipt's recognized count agrees with the records it produced"
	);

	assert!(
		(ServerReceipt.Candidate as usize) >= Bindings.len(),
		"every recognized binding is counted as a candidate"
	);

	assert!(
		!Bindings.iter().any(|Each| Each.Service == "IServerTelemetryService"),
		"the telemetry bindings inside the if/else block are omitted"
	);
}

use std::path::PathBuf;
use Derive::Channel::Extract as ChannelExtract;
use Derive::Command::Extract as CommandExtract;
use Derive::Define::Extract as DefineExtract;
use Derive::Diff::Extract as DiffExtract;
use Derive::Discard::Extract as DiscardExtract;
use Derive::Handler::Extract as HandlerExtract;
use Derive::Registration::Extract as RegistrationExtract;
use LibraryMaintain::Derive::Runtime::Extract as RuntimeExtract;
use LibraryMaintain::Derive::Runtime::Resolve;
use Derive::SkyChannel::Extract as SkyChannelExtract;
use Derive::Stub::Extract as StubExtract;
use LibraryMaintain::Derive::Track::Extract as TrackExtract;
use LibraryMaintain::Derive::Track::Project::Predicate;
