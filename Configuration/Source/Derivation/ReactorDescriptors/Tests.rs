//! # Derivation::ReactorDescriptors::Tests: unit tests for descriptor validation over the typed IPC table
//!
//! ## Contract
//!
//! - Preserves the former inline `mod Tests` cases verbatim; they exercise Common::IPC::Descriptor directly.
//!
//! ## Limits
//!
//! - Test-only leaf; no ReactorDescriptors internals are referenced.

use Common::IPC::Descriptor::{Binding, CommandArg, Kind, Route, Table, Validate};

const Bad_Args: &[CommandArg] = &[CommandArg { Name: "", Source: "Positional(0)", Kind: "JSON", Required: true }];

fn Base_Rows() -> Vec<Common::IPC::Descriptor::Row::Struct> { Table::Rows().to_vec() }

#[test]
fn Descriptor_Validate_Rejects_Duplicate_Wire_And_Event_Variant() {
	let mut Rows = Base_Rows();
	let Channels: Vec<usize> = Rows.iter().enumerate().filter(|(_, Each)| Each.Kind == Kind::Channel).map(|(Index, _)| Index).collect();
	Rows[Channels[1]].Wire = Rows[Channels[0]].Wire;
	let Findings = Validate::Rows(&Rows);
	assert!(Findings.iter().any(|Each| Each.contains("duplicate Channel wire")), "{Findings:?}");
	let mut Rows = Base_Rows();
	let Events: Vec<usize> = Rows.iter().enumerate().filter(|(_, Each)| Each.Kind == Kind::Event).map(|(Index, _)| Index).collect();
	Rows[Events[1]].Variant = Rows[Events[0]].Variant;
	let Findings = Validate::Rows(&Rows);
	assert!(Findings.iter().any(|Each| Each.contains("duplicate Event variant")), "{Findings:?}");
}

#[test]
fn Descriptor_Validate_Rejects_Missing_Wire_And_Unknown_Referents() {
	let mut Rows = Base_Rows();
	let Event = Rows.iter().position(|Each| Each.Kind == Kind::Event).expect("event row");
	Rows[Event].Wire = "";
	let Findings = Validate::Rows(&Rows);
	assert!(Findings.iter().any(|Each| Each.contains("needs a variant and a sky:// wire")), "{Findings:?}");
	let mut Rows = Base_Rows();
	let Route_Row = Rows.iter().position(|Each| matches!(Each.Route, Some(Route::DisabledWire { .. }))).expect("disabled route");
	Rows[Route_Row].Route = Some(Route::DisabledWire { Wire: "missing:wire", Reason: "test" });
	let Findings = Validate::Rows(&Rows);
	assert!(Findings.iter().any(|Each| Each.contains("is not a Channel wire")), "{Findings:?}");
	let mut Rows = Base_Rows();
	let Binding_Row = Rows.iter().position(|Each| Each.Binding.is_some()).expect("binding row");
	Rows[Binding_Row].Binding = Some(Binding::ChannelEvent { Channel: "TestChannel", Event: "TestEvent", Wire: "sky://missing" });
	let Findings = Validate::Rows(&Rows);
	assert!(Findings.iter().any(|Each| Each.contains("is not a SkyEvent wire")), "{Findings:?}");
}

#[test]
fn Descriptor_Validate_Rejects_Bad_Command_Spec() {
	let mut Rows = Base_Rows();
	let Command = Rows.iter().position(|Each| Each.Command.is_some()).expect("command row");
	let mut Spec = Rows[Command].Command.expect("command spec");
	Spec.Channel = "WrongChannel";
	Spec.Capability = "";
	Spec.Args = Bad_Args;
	Rows[Command].Command = Some(Spec);
	let Findings = Validate::Rows(&Rows);
	assert!(Findings.iter().any(|Each| Each.contains("channel field disagrees")), "{Findings:?}");
	assert!(Findings.iter().any(|Each| Each.contains("is missing result/target/capability/context/contract")), "{Findings:?}");
	assert!(Findings.iter().any(|Each| Each.contains("incomplete argument")), "{Findings:?}");
}
