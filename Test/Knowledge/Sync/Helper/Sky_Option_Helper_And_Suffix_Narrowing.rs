//! # Test::Knowledge::Sync::Helper::Sky_Option_Helper_And_Suffix_Narrowing: A helper returning `Option<(&str, Value)>` with `Some((Const, ...))` match

/// A helper returning `Option<(&str, Value)>` with `Some((Const, ...))` match
/// arms resolves through `?`, and a dynamic `format!` prefix narrows to the
/// suffix literals named in the module instead of every wire sharing it.
#[test]
fn Fn() {

	let Events = vec![
		LibraryMaintain::Derive::Channel::Project::Event::Struct {
			Variant:"WebviewSetTitle".to_string(),

			Wire:"sky://webview/setTitle".to_string(),
		},

		LibraryMaintain::Derive::Channel::Project::Event::Struct {
			Variant:"WebviewSetHTML".to_string(),

			Wire:"sky://webview/set-html".to_string(),
		},

		LibraryMaintain::Derive::Channel::Project::Event::Struct {
			Variant:"WebviewFindInFrame".to_string(),

			Wire:"sky://webview/findInFrame".to_string(),
		},
	];

	let Option_Helper = SkyChannel::Extract::Emit::Rust::Fn(
		concat!(
			"const FindInFrame_Event:&str = \"sky://webview/findInFrame\";\n",

			"fn Event_Of(Command:&str) -> Option<(&'static str, Value)> {\n",

			"	match Command {\n",

			"		\"webview:findInFrame\" => {\n",

			"			Some((FindInFrame_Event, payload()))\n",

			"		},\n",

			"		_ => None,\n",

			"	}\n",

			"}\n",

			"fn f() -> Option<()> {\n",

			"	let (Event, Payload) = Event_Of(\"x\")?;\n",

			"	handle.emit(Event, &Payload);\n",

			"	Some(())\n",

			"}\n",
		),

		"Webview.rs",

		&Events,
	)
	.expect("the option-helper fixture parses");

	let Names:Vec<&str> =
		Option_Helper.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(Names, vec!["sky://webview/findInFrame"]);

	let Narrowed = SkyChannel::Extract::Emit::Rust::Fn(
		concat!(
			"//! Emits `sky://webview/<suffix>` for `setTitle` and `setHtml`.\n",

			"fn f() {\n",

			"	let Name = format!(\"sky://webview/{}\", Suffix);\n",

			"	handle.emit(&Name, payload);\n",

			"}\n",
		),

		"WebviewLifecycle.rs",

		&Events,
	)
	.expect("the suffix fixture parses");

	let Names:Vec<&str> =
		Narrowed.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(Names, vec!["sky://webview/setTitle", "sky://webview/set-html"]);
}

use std::path::PathBuf;

use LibraryMaintain::Derive::{
	Channel::{Extract, Extract::RouteTable},
	Define,
	Handler,
	SkyChannel,
	Stub,
};
