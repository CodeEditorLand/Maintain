//! # Test::RelayTable::Cases::Method_Table_Resolves: Method_Table_Resolves

#[test]
fn Fn() {

	let Base = crate::Support::Root::Fn();

	let RelayText = crate::Support::Read::Fn(
		&Base.join("../Cocoon/Source/Protocol/Relay/Value/MethodTable.ts"),
	);

	let ContextText = crate::Support::Read::Fn(
		&Base.join("../Cocoon/Configuration/Generated/MainContext.ts"),
	);

	let ChannelText = crate::Support::Read::Fn(
		&Base.join("../Common/Configuration/Source/Workbench/IPC/Channel.rs"),
	);

	let ClaimsText = crate::Support::Read::Fn(
		&Base.join("../Mountain/Configuration/Generated/Rest/EffectClaims.rs"),
	);

	let RoutesText = crate::Support::Read::Fn(&Base.join(
		"../Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericRequest/Dispatcher.rs",
	));

	let Table = Relay::Record::Table::Fn::Fn(
		&RelayText,

		"Cocoon/Source/Protocol/Relay/Value/MethodTable.ts",
	)
	.expect("MethodTable.ts extracts");

	let Context = Relay::Source::MainContext::Fn::Fn(
		&ContextText,

		"Cocoon/Configuration/Generated/MainContext.ts",
	)
	.expect("MainContext.ts extracts");

	let Channel = Relay::Source::Channel::Fn(
		&ChannelText,

		"Common/Configuration/Source/Workbench/IPC/Channel.rs",
	)
	.expect("Channel.rs wires extract");

	let Claims = Relay::Source::Claims::Fn(
		&ClaimsText,

		"Mountain/Configuration/Generated/Rest/EffectClaims.rs",
	)
	.expect("EffectClaims.rs claims extract");

	let Routes = Relay::Source::Routes::Fn::Fn(
		&RoutesText,

		"Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericRequest/Dispatcher.rs",
	)
	.expect("Dispatcher.rs routes extract");

	let Vocabulary = Relay::Check::Vocabulary::Fn::Fn(Channel, Claims, Routes);

	let Report = Relay::Check::Validate::Fn(&Table, &Context, &Vocabulary);

	println!(
		"relay_entries={} resolved={} unresolved={} dangling={} shapes={} \
		 methods={} channel_wires={} claims={} routes={}",
		Table.Entry.len(),

		Report.Resolved.len(),

		Report.Unresolved.len(),

		Report.Dangling.len(),

		Context.Shapes.len(),

		Context.Methods,

		Vocabulary.Channel.len(),

		Vocabulary.Claims.len(),

		Vocabulary.Routes.len(),
	);

	if !Report.Unresolved.is_empty() {
		println!(
			"Unresolved MethodTable keys (reported, not guessed): {:?}",

			Report.Unresolved
		);
	}

	// Non-vacuous extraction guards.
	assert_eq!(
		Table.Entry.len(),

		67,

		"expected 67 MethodTable entries, read {}",

		Table.Entry.len()
	);

	assert_eq!(
		Context.Shapes.len(),

		89,

		"expected 89 MainContext shapes, read {}",

		Context.Shapes.len()
	);

	assert_eq!(
		Context.Methods, 565,

		"expected 565 MainContext method rows, read {}",

		Context.Methods
	);

	assert!(
		!Vocabulary.Channel.is_empty(),

		"no DefineChannels! wires read from Channel.rs"
	);

	assert!(!Vocabulary.Claims.is_empty(), "no EffectClaims::Rows claims read");

	assert!(
		!Vocabulary.Routes.is_empty(),

		"no explicit Routes keys read from Dispatcher.rs"
	);

	// Every key is either resolved or explicitly reported.
	assert_eq!(
		Report.Resolved.len() + Report.Unresolved.len(),

		Table.Entry.len(),

		"validation did not classify every MethodTable entry"
	);

	assert!(
		Report.Resolved.len() >= 62,

		"only {} MethodTable keys resolve against MainContext (at least 62 \
		 expected)",
		Report.Resolved.len()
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

	// Every value resolves against the Mountain wire vocabulary.
	assert!(
		Report.Dangling.is_empty(),

		"{} MethodTable values resolve to no Mountain wire vocabulary: {:?}",

		Report.Dangling.len(),

		Report.Dangling
	);

	assert_eq!(
		Report.Evidence.len(),

		Table.Entry.len(),

		"every table value must carry one vocabulary proof"
	);

	// No new unresolved key may appear beyond the known hand-authored list.
	let Unexpected:Vec<&String> = Report
		.Unresolved
		.iter()
		.filter(|Each| {
			!crate::Config::KnownUnresolved::Const.contains(&Each.as_str())
		})
		.collect();

	assert!(
		Unexpected.is_empty(),

		"{} MethodTable keys are absent from MainContext and not on the known \
		 hand-authored list: {:?}",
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

	// The unresolved set, if present, is the known hand-authored set.
	for Key in crate::Config::KnownUnresolved::Const {
		assert!(
			Report.Unresolved.iter().any(|Each| Each.as_str() == *Key)
				|| Report.Resolved.iter().any(|Each| Each.as_str() == *Key),

			"{Key} is neither resolved nor reported unresolved"
		);
	}
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use LibraryMaintain::Derive::Relay;
