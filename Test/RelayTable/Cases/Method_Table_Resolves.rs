//! # Test::RelayTable::Cases::Method_Table_Resolves: Method_Table_Resolves

#[test]
fn Method_Table_Resolves() {

	let Base = crate::Support::Root::Fn();

	let RelayText = crate::Support::Read::Fn(
		&Base.join("../Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts"),
	);

	let ChannelText = crate::Support::Read::Fn(
		&Base.join("../Common/Configuration/Source/Workbench/IPC/Channel.rs"),
	);

	let Store_Path = Base.join(Common::Profile::Layout::Build::StoreFile::Const);

	let RoutesText = crate::Support::Read::Fn(&Base.join(
		"../Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericRequest/Dispatcher/Routes.rs",
	));

	let Table = Relay::Record::Table::Fn::Fn(
		&RelayText,

		"Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",
	)
	.expect("MainThreadProtocol.ts extracts");

	let Context = Relay::Source::MainContext::Fn::Fn(
		&RelayText,

		"Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",
	)
	.expect("MainThreadProtocol.ts MainThreadMethodRows extracts");

	let Channel = Relay::Source::Channel::Fn(
		&ChannelText,

		"Common/Configuration/Source/Workbench/IPC/Channel.rs",
	)
	.expect("Channel.rs wires extract");

	let Claim_Rows = Store::Upstream::EffectClaim::Read(&Store_Path)
		.expect("Target/Knowledge.redb EffectClaim rows read");

	let Claims:Vec<Relay::Record::Claim::RecordClaim> = Claim_Rows
		.iter()
		.map(|Row| Relay::Record::Claim::RecordClaim {
			Domain:Row.Domain.clone(),

			Pattern:Row.Method.clone(),

			Kind:Row.Kind.clone(),
		})
		.collect();

	let Routes = Relay::Source::Routes::Fn::Fn(
		&RoutesText,

		"Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericRequest/Dispatcher/Routes.rs",
	)
	.expect("Dispatcher/Routes.rs routes extract");

	let Vocabulary = Relay::Check::Vocabulary::Fn::Fn(Channel, Claims, Routes);

	let Report = Relay::Check::Validate::Fn(&Table, &Context, &Vocabulary);

	println!(
		"relay_entries={} legacy_entries={} resolved={} unresolved={} \
		 dangling={} evidence={} shapes={} methods={} channel_wires={} \
		 claims={} routes={}",
		Table.Entry.len(),

		Table.Legacy.len(),

		Report.Resolved.len(),

		Report.Unresolved.len(),

		Report.Dangling.len(),

		Report.Evidence.len(),

		Context.Shapes.len(),

		Context.Methods,

		Vocabulary.Channel.len(),

		Vocabulary.Claims.len(),

		Vocabulary.Routes.len(),
	);

	if !Report.Unresolved.is_empty() {
		println!(
			"Unresolved legacy MainThreadProtocol keys (reported, not guessed): {:?}",

			Report.Unresolved
		);
	}

	if !Report.Dangling.is_empty() {
		println!(
			"Known Gate-domain MainThreadProtocol values outside the strict route/claim vocabulary: {:?}",

			Report.Dangling
		);
	}

	// Non-vacuous extraction guards.
	assert_eq!(
		Table.Entry.len(),

		Context.Methods + Table.Legacy.len(),

		"expected MainThreadMethodTable entries to equal generated method rows plus legacy rows, read {}",

		Table.Entry.len()
	);

	assert_eq!(
		Table.Legacy.len(),

		crate::Config::KnownUnresolved::Const.len(),

		"expected every known unresolved legacy key to be a generated legacy wire row, read {}",

		Table.Legacy.len()
	);

	assert!(
		!Context.Shapes.is_empty(),

		"expected generated MainThreadProtocol shapes with methods, read 0"
	);

	assert!(
		Context.Methods >= Context.Shapes.len(),

		"every generated shape with methods must own at least one method"
	);

	assert!(
		!Vocabulary.Channel.is_empty(),

		"no DefineChannels! wires read from Channel.rs"
	);

	assert!(
		!Vocabulary.Claims.is_empty(),

		"no Store::Upstream::EffectClaim rows read"
	);

	assert!(
		!Vocabulary.Routes.is_empty(),

		"no explicit Routes keys read from Dispatcher/Routes.rs"
	);

	// Every key is either resolved or explicitly reported.
	assert_eq!(
		Report.Resolved.len() + Report.Unresolved.len(),

		Table.Entry.len(),

		"validation did not classify every MainThreadMethodTable entry"
	);

	assert_eq!(
		Report.Resolved.len(),

		Context.Methods,

		"expected every generated MainThread row to resolve against MainThreadMethodRows, resolved {}",

		Report.Resolved.len()
	);

	assert_eq!(
		Report.Unresolved.len(),

		Table.Legacy.len(),

		"expected only the explicit legacy rows to be absent from MainThreadMethodRows, unresolved {:?}",

		Report.Unresolved
	);

	assert!(
		Report
			.Resolved
			.iter()
			.any(|Each| Each.as_str() == "MainThreadFileSystemShape/$readFile"),

		"MainThreadFileSystemShape/$readFile did not resolve"
	);

	assert!(
		Report.Resolved.iter().any(|Each| {
			Each.as_str() == "MainThreadTreeViewsShape/$resolveDropFileData"
		}),

		"MainThreadTreeViewsShape/$resolveDropFileData did not resolve"
	);

	// Every wire resolves against the strict Mountain wire vocabulary: the two
	// Diagnostics wires are exact `EffectClaims` rows routed by Mountain's
	// `Track::Effect::CreateEffectForRequest::Diagnostics::CreateEffect`.
	let Dangling_Keys:Vec<&str> =
		Report.Dangling.iter().map(|(Key, _)| Key.as_str()).collect();

	assert_eq!(
		Dangling_Keys.as_slice(),

		crate::Config::KnownDangling::Const,

		"unexpected MainThreadMethodTable values resolve to no strict Mountain \
		 wire vocabulary: {:?}",
		Report.Dangling
	);

	assert_eq!(
		Report.Evidence.len() + Report.Dangling.len(),

		Table.Entry.len(),

		"every table value must carry one vocabulary proof or one known Gate-domain exception"
	);

	assert_eq!(
		Report.Evidence.len(),

		Table.Entry.len(),

		"expected one strict vocabulary proof per MainThreadMethodTable entry, read {}",

		Report.Evidence.len()
	);

	// No new unresolved key may appear beyond the explicit legacy list.
	let Unexpected:Vec<&String> = Report
		.Unresolved
		.iter()
		.filter(|Each| {
			!crate::Config::KnownUnresolved::Const.contains(&Each.as_str())
		})
		.collect();

	assert!(
		Unexpected.is_empty(),

		"{} MainThreadMethodTable keys are absent from MainThreadMethodRows and not explicit legacy rows: {:?}",

		Unexpected.len(),

		Unexpected
	);

	// Vocabulary source proofs: an explicit route, a generated claim, a
	// channel wire and a generated output claim.
	assert_eq!(
		Vocabulary.Resolve("fs.readFile"),

		Some("Route:fs.readFile".to_string())
	);

	assert_eq!(
		Vocabulary.Resolve("UserInterface.ShowOpenDialog"),

		Some("Channel:UserInterface.ShowOpenDialog".to_string())
	);

	assert_eq!(
		Vocabulary.Resolve("output.show"),

		Some("Claim:WindowUI:output.show:Exact".to_string())
	);

	let TreeProof = Report
		.Evidence
		.iter()
		.find(|(Key, _)| {
			Key.as_str() == "MainThreadTreeViewsShape/$resolveDropFileData"
		})
		.map(|(_, Proof)| Proof.as_str());

	assert!(
		TreeProof
			.map(|Proof| Proof.starts_with("Claim:TreeView:$tree:"))
			.unwrap_or(false),

		"$tree:resolveDropFileData did not resolve through the TreeView \
		 prefix claim: {TreeProof:?}"
	);

	// The unresolved set, if present, is the explicit legacy set.
	for Key in crate::Config::KnownUnresolved::Const {
		assert!(
			Report.Unresolved.iter().any(|Each| Each.as_str() == *Key)
				|| Report.Resolved.iter().any(|Each| Each.as_str() == *Key),

			"{Key} is neither resolved nor reported unresolved"
		);
	}

	// Every explicit legacy row is unresolved against MainThreadMethodRows and
	// keeps its declared wire in the generated table.
	for (Key, Wire) in &Table.Legacy {
		assert!(
			Report.Unresolved.iter().any(|Each| Each.as_str() == Key),

			"legacy row {Key} unexpectedly resolved against MainThreadMethodRows"
		);

		assert!(
			Table
				.Entry
				.iter()
				.any(|Each| Each.Key == *Key && Each.Wire == *Wire),

			"legacy row {Key} is missing from MainThreadMethodTable or changed wire"
		);
	}
}

use Derive::Relay;
