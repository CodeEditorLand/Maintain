//! # Test::Validate::Extractor::Handler::extract_generate_handler_reads_cfg_gated_and_unconditional_commands: Extract generate handler reads cfg gated and unconditional commands.

/// Extract generate handler reads cfg gated and unconditional commands.
#[test]
fn extract_generate_handler_reads_cfg_gated_and_unconditional_commands() {
	let Source = [
		"fn Build() {",

		"\tlet _ = tauri::generate_handler![",

		"\t\tcrate::Binary::Host::Tray::SwitchTrayIcon::SwitchTrayIcon,",

		"",

		"\t\tcrate::Binary::IPC::Message::InvokeCommand::MountainIPCInvoke,",

		"",

		"\t\t#[cfg(feature = \"DebugREPL\")]",

		"\t\tcrate::Binary::Host::DebugREPL::ResultCommand::DebugREPLResult,",

		"",

		"\t\t#[cfg(feature = \"MistDNS\")]",

		"\t\tcrate::Binary::Build::Support::DNSCommands::Command::Server::dns_get_server_info,",

		"\t];",

		"}",
	]
	.join("\n");

	let Handler = Parse::Rust::Handler::Extract_Generate_Handler::Fn(&Source)
		.expect("syn parses")
		.expect("handler present");

	let Pairs: Vec<(String, Option<String>)> = Handler
		.Entries
		.iter()
		.map(|Each| (Each.Name.clone(), Each.Cfg.clone()))
		.collect();

	assert_eq!(
		Pairs,
		vec![
			(String::from("SwitchTrayIcon"), None),
			(String::from("MountainIPCInvoke"), None),
			(
				String::from("DebugREPLResult"),
				Some(String::from("feature:DebugREPL"))
			),
			(
				String::from("dns_get_server_info"),
				Some(String::from("feature:MistDNS"))
			),
		]
	);
}

use ::ValidateModel::Parse;
