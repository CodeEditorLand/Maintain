//! # Build::Driver::Substitute::Pipeline::CLI: The `Maintain Substitute --Service <ID@Module> [--DryRun]` entry point:

use std::path::PathBuf;
use bbtree::unsync::BBTreeMap;
use crate::Build::Driver::Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome};

use self::Fn as CLI;
use crate::Build::Driver::Substitute::Contract::Producer::Const as Producer;
use crate::Build::Driver::Substitute::Contract::Context::Struct as Context;
use crate::Build::Driver::Substitute::Hook::Resolve::Fn as Resolve;
use crate::Build::Driver::Substitute::Render::Rust_Type::Fn as Rust_Type;
use crate::Build::Driver::Substitute::Render::Ident::Fn as Ident;
use crate::Build::Driver::Substitute::Render::Write_Contract::Fn as Write_Contract;
use crate::Build::Driver::Substitute::Contract::Modifiers::Const as Modifiers;
use crate::Build::Driver::Substitute::Render::Member_Name::Fn as Member_Name;
use crate::Build::Driver::Substitute::Render::Visible::Fn as Visible;
use crate::Build::Driver::Substitute::Hook::Contract::Fn as Contract;
use crate::Build::Driver::Substitute::Hook::Lower::Fn as Lower;
use crate::Build::Driver::Substitute::Hook::Wire::Fn as Wire;
use crate::Build::Driver::Substitute::Hook::Verify::Fn as Verify;
use crate::Build::Driver::Substitute::Hook::Settle::Fn as Settle;
use crate::Build::Driver::Substitute::Pipeline::Handler_For::Fn as Handler_For;
use crate::Build::Driver::Substitute::Pipeline::Run::Fn as Run;

/// The `Maintain Substitute --Service <ID@Module> [--DryRun]` entry point:
/// derive the substitution plan from the `Procedure/Substitute` port, print
/// it on a dry run, or resolve the service from the store, fold the plan,
/// persist the `Step` rows, settle, derive and write the receipt, append the
/// reduction and refresh the keys.
///
/// # Errors
///
/// Returns `Runtime::Error::Enum::Refused` when the port is absent, the plan
/// cannot be derived, the service is undeclared, the fold refuses, or a store
/// read, write, settle, receipt, reduction or key refresh fails.
pub fn Fn(
	Service:&str,

	DryRun:bool,
) -> crate::Runtime::Error::Result::Type<()> {
	let Root = crate::Runtime::Root::Fn::Fn()?;

	let Knowledge = Root.join("Target/Knowledge.redb");

	let Profile = String::from("Substitute");

	let Port = Store::Workflow::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Substitute")
		.ok_or_else(|| {
			crate::Runtime::Error::Enum::Refused(String::from(
				"substitute plan refused: port `Procedure/Substitute` is not \
				 declared",
			))
		})?;

	let Plan = Store::Workflow::Procedure::Plan::Fn(&Port, &Profile, Service)
		.map_err(crate::Runtime::Error::Enum::Refused)?;

	if DryRun {
		println!("substitute plan {}", Store::Workflow::Procedure::Plan_Digest::Fn(&Plan));

		for (Index, Step) in Plan.iter().enumerate() {
			println!(
				"substitute step {}/{} {} digest={}",
				Index + 1,
				Plan.len(),
				Step.ID,
				&Step.Digest[..12]
			);
		}

		println!("Dry run complete. No changes made.");

		return Ok(());
	}

	let Services =
		crate::Build::Contract::Fact::Read::Fn(&Knowledge, "services", Store::Contract::Service::Read)
			.map_err(|Cause| {
				crate::Runtime::Error::Enum::Refused(format!(
					"substitute {Service}: services unreadable: {Cause}"
				))
			})?;

	let Row = M!(Let_Some(
		Services
			.into_iter()
			.find(|Each| format!("{}@{}", Each.ID, Each.Module) == Service),
		Row,
		{
			return Err(crate::Runtime::Error::Enum::Refused(format!(
				"substitute {Service}: service is not declared in the store"
			)));
		}
	));

	let Boundaries = Store::Interface::Boundary::Read(&Knowledge).map_err(|Cause| {
		crate::Runtime::Error::Enum::Refused(format!(
			"substitute {Service}: boundaries unreadable: {Cause}"
		))
	})?;

	let Holes = Boundaries
		.iter()
		.find(|Each| Each.Service == Service)
		.map(|Each| Each.Holes)
		.unwrap_or(0);

	let Consumers = crate::Build::Contract::Fact::Read::Fn(
		&Knowledge,
		"consumers",
		Store::Projection::Consumer::Read,
	)
	.map_err(|Cause| {
		crate::Runtime::Error::Enum::Refused(format!(
			"substitute {Service}: consumers unreadable: {Cause}"
		))
	})?;

	let mut Mix:BBTreeMap<String, usize> = BBTreeMap::new();

	for One in Consumers.iter().filter(|Each| Each.Service == Service) {
		*Mix.entry(One.Context.clone()).or_default() += 1;
	}

	let Context = Context {
		Consumers:Mix,

		Dependents:Row.Dependents,

		Environment:Vec::new(),

		Holes,

		Knowledge:Knowledge.clone(),

		Module:Row.Module,

		Rest:Constructive::Requirement::Binary::Fn("Rest", &Root, false),

		Root:Root.clone(),

		Service:String::from(Service),

		Side:Row.Side,

		Symbol:Row.Symbol,
	};

	let (Steps, Outcome) = Run(&Plan, &Context);

	crate::Build::Driver::Procedure::Finish::Fn(
		&Knowledge,
		&Steps,
		Outcome,
		Knowledge.is_file(),
		&crate::Build::Driver::Procedure::Settle::Struct {
			Name:"substitute",

			Procedure:"Procedure/Substitute",

			Receipt_Prefix:"substitute",

			Subject:Service,

			Scope:Service,
		},
	)?;

	Ok(())
}
