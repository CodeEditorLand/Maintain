//! # REPL: the live REPL over the Knowledge store
//!
//! ## What this is
//!
//! A line-oriented REPL over `Target/Knowledge.redb`: query the facts and model
//! the build derives (capabilities, compositions, routes, manifests, commands,
//! services, channels, conditions, proxies, schemas, machines, plans, changes),
//! inspect and insert state-machine transitions, and advance a machine. It is
//! the development surface for the rail/reducer/subscription model while the
//! build runs.
//!
//! ## Why it exists
//!
//! The store is the live state of the build; a REPL lets a developer (human or
//! agent) ask "what is the current capability of the system?" and change the
//! machine table without editing source. Rest provisions the facts (OXC); the
//! REPL reads them.
//!
//! ## What it refuses
//!
//! - An unknown command: named, with a hint to `help`.
//! - A malformed `machine add`: refused with the expected shape.

use std::{
	io::{BufRead, Write},
	path::PathBuf,
};

pub mod CommitREPL;

pub mod Condense;

pub mod Document;

pub mod Publish;

fn Store_Path(Store:Option<String>) -> Result<PathBuf, String> {
	let LandRoot = crate::Runtime::Root::Resolve::Fn()
		.map_err(|_| String::from("resolve the Land root"))?;

	Ok(match Store {
		Some(Each) => PathBuf::from(Each),

		None => LandRoot.join("Target").join("Knowledge.redb"),
	})
}

/// Run the REPL until `quit`/`exit` or EOF.
pub fn Fn(Store:Option<String>) -> Result<(), String> {
	let Path = Store_Path(Store)?;

	REPL::Telemetry::Begin();

	match std::env::var("REPLTelemetry").ok().as_deref() {
		Some("off") | Some("false") | Some("0") => {},

		_ => REPL::Telemetry::Set(true),
	}

	println!("Land REPL - store {}", Path.display());

	println!("type `help` for commands; `quit` to leave");

	let Stdin = std::io::stdin();

	let mut Input = Stdin.lock();

	let mut Line = String::new();

	let mut Code_Mode = false;

	let mut Watched =
		Store::Change::Read(&Path).map(|Each| Each.len()).unwrap_or(0);

	let mut Commit = CommitREPL::State::default();

	loop {
		print!("{}", if Code_Mode { "code> " } else { "land> " });

		let _ = std::io::stdout().flush();

		Line.clear();

		let Read = match Input.read_line(&mut Line) {
			Ok(Value) => Value,

			Err(_) => break,
		};

		if Read == 0 {
			break;
		}

		let Trimmed = Line.trim().to_string();

		if Trimmed.is_empty() {
			continue;
		}

		if Code_Mode {
			if Trimmed == "exit" || Trimmed == ".." {
				Code_Mode = false;

				continue;
			}

			let Started = std::time::Instant::now();

			let Outcome = crate::Code::Eval(&Path, &Trimmed);

			REPL::Telemetry::Record(
				"code",
				&[&Trimmed],
				Started.elapsed(),
				Outcome.as_ref().err().map(|Each| Each.as_str()),
			);

			if let Err(Why) = Outcome {
				println!("code: {Why}");
			}

			continue;
		}

		if let Some(Rest) = Trimmed.strip_prefix(':') {
			let Started = std::time::Instant::now();

			let Outcome = crate::Code::Eval(&Path, Rest);

			REPL::Telemetry::Record(
				":",
				&[Rest],
				Started.elapsed(),
				Outcome.as_ref().err().map(|Each| Each.as_str()),
			);

			if let Err(Why) = Outcome {
				println!("code: {Why}");
			}

			continue;
		}

		let Words:Vec<&str> = Trimmed.split_whitespace().collect();

		if Words.is_empty() {
			continue;
		}

		match Words[0] {
			"quit" | "exit" => break,

			"code" => {
				Code_Mode = true;

				println!(
					"code mode - `type <Name>`, `member <Type>.<Name>`, `hole \
					 <prefix>`, `schema <prefix>`, `meaning <ts>`, `feature \
					 <Name>`, `when <flag>`, `land <rust>`, `help`; `exit` \
					 leaves"
				);
			},

			_ => {},
		}

		if Words[0] == "code" {
			continue;
		}

		let Started = std::time::Instant::now();

		if Words[0] == "quit" || Words[0] == "exit" {
			break;
		}

		let Outcome = Dispatch(&Path, &Words, &mut Watched, &mut Commit);

		REPL::Telemetry::Record(
			&Words[0],
			&Words[1..],
			Started.elapsed(),
			Outcome.as_ref().err().map(|Each| Each.as_str()),
		);

		if let Err(Why) = Outcome {
			REPL::Telemetry::End();

			REPL::Telemetry::Flush();

			return Err(Why);
		}
	}

	REPL::Telemetry::End();

	REPL::Telemetry::Flush();

	Ok(())
}

fn Dispatch(
	Path:&std::path::Path,

	Words:&[&str],

	Watched:&mut usize,

	Commit:&mut CommitREPL::State,
) -> Result<(), String> {
	match Words[0] {
		"quit" | "exit" => return Ok(()),

		"help" => Help(),

		"publish" => {
			let LandRoot = crate::Runtime::Root::Resolve::Fn()
				.map_err(|_| String::from("resolve the Land root"))?;

			Publish::Fn(&LandRoot)?;
		},

		"run" => {
			let LandRoot = crate::Runtime::Root::Resolve::Fn()
				.map_err(|_| String::from("resolve the Land root"))?;

			match Words.get(1).copied() {
				Some("publish") => Publish::Run(&LandRoot)?,

				_ => println!("usage: run publish"),
			}
		},

		"watch" => {
			let Rows = Store::Change::Read(&Path)?;

			if Rows.len() <= *Watched {
				println!("watch: no new changes ({} total)", Rows.len());
			} else {
				for Each in &Rows[*Watched..] {
					println!(
						"  {}  {}  {}  {}",
						Each.At, Each.Path, Each.Predicate, Each.Verdict
					);
				}

				println!("watch: {} new change(s)", Rows.len() - *Watched);
			}

			*Watched = Rows.len();
		},

		"exits" => {
			let Filter = Words.get(1).copied().unwrap_or("").to_lowercase();

			let Rows = Store::Terminal::Read(&Path).unwrap_or_default();

			println!("{} terminal(s)", Rows.len());

			for Each in &Rows {
				if !Filter.is_empty()
					&& !Each.Id.to_lowercase().contains(&Filter)
					&& !Each.Owner.to_lowercase().contains(&Filter)
					&& !Each.Kind.to_lowercase().contains(&Filter)
				{
					continue;
				}

				println!(
					"  {:<24} {:<9} {:<9} {}  code={}",
					Each.Id, Each.Owner, Each.Kind, Each.Trigger, Each.Code
				);
			}
		},

		"terminal" => {
			if Words.len() < 2 {
				println!("usage: terminal <id>");

				return Ok(());
			}

			let Rows = Store::Terminal::Read(&Path).unwrap_or_default();

			match Rows.iter().find(|Each| Each.Id == Words[1]) {
				Some(One) => {
					println!(
						"{} owner={} kind={} trigger={} code={} cleanup={} \
						 gate={}",
						One.Id,
						One.Owner,
						One.Kind,
						One.Trigger,
						One.Code,
						One.Cleanup.join(" -> "),
						One.Gate
					)
				},

				None => println!("exit `{}` is absent", Words[1]),
			}
		},

		"errors" => {
			let Rows = Store::Error::Read(&Path).unwrap_or_default();

			println!("{} error contract(s)", Rows.len());

			for Each in &Rows {
				println!(
					"  {:<28} {:<14} {:<8} {}  when={} recovery={}",
					Each.Id,
					Each.Boundary,
					Each.Kind,
					Each.Code,
					Each.When,
					Each.Recovery
				);
			}
		},

		"ipc" => {
			let Channels = Store::Channel::Read(&Path).unwrap_or_default();

			let Proxies = Store::Proxy::Read(&Path).unwrap_or_default();

			let Services = Store::Service::Read(&Path).unwrap_or_default();

			let Routes = Store::Route::Read(&Path).unwrap_or_default();

			let Routed =
				Routes.iter().filter(|Each| Each.State == "Routed").count();

			println!(
				"ipc: channels {} proxies {} services {} routes {} ({} routed)",
				Channels.len(),
				Proxies.len(),
				Services.len(),
				Routes.len(),
				Routed
			);

			for Each in Proxies.iter().take(12) {
				println!(
					"  proxy {:<32} interface={} side={}",
					Each.Id, Each.Interface, Each.Side
				);
			}
		},

		"position" => {
			// The stored Position table (derived by Position::Derive) answers
			// first; the live computation below is the fallback before it has
			// been written.
			let Rows = Store::Position::Read(&Path).unwrap_or_default();

			if !Rows.is_empty() {
				println!("position: derived -> modelled -> implemented");

				for One in &Rows {
					let Pct = if One.Discovered > 0 {
						One.Implemented as f64 * 100.0
							/ One.Discovered as f64
					} else {
						0.0
					};

					println!(
						"  {:<12} derived {:<6} implemented {:<4} ({:.2}%)",
						One.Family, One.Discovered, One.Implemented, Pct
					);
				}

				return Ok(());
			}

			let Commands =
				Store::Command::Read(&Path).unwrap_or_default().len();

			let Services =
				Store::Service::Read(&Path).unwrap_or_default().len();

			let Channels =
				Store::Channel::Read(&Path).unwrap_or_default().len();

			let Proxies = Store::Proxy::Read(&Path).unwrap_or_default().len();

			let Schemas = Store::Schema::Read(&Path).unwrap_or_default().len();

			let Routes = Store::Route::Read(&Path).unwrap_or_default().len();

			let Routed = Store::Route::Read(&Path)
				.unwrap_or_default()
				.iter()
				.filter(|Each| Each.State == "Routed")
				.count();

			let Capabilities =
				Store::Capability::Read(&Path).unwrap_or_default();

			let Compiled =
				Capabilities.iter().filter(|Each| Each.Compiled).count();

			let Machines =
				Store::Machine::Read(&Path).unwrap_or_default().len();

			println!("position: derived -> modelled -> implemented");

			for (Family, Derived, Implemented) in [
				("commands", Commands, Routes),
				("services", Services, Capabilities.len()),
				("channels", Channels, 0),
				("proxies", Proxies, 0),
				("schemas", Schemas, 0),
				("machines", 0, Machines),
			] {
				let Pct = if Derived > 0 {
					Implemented as f64 * 100.0 / Derived as f64
				} else {
					0.0
				};

				println!(
					"  {:<10} derived {:<6} implemented {:<4} ({:.2}%)",
					Family, Derived, Implemented, Pct
				);
			}

			println!(
				"  routes {} routed {} compiled capabilities {}",
				Routes, Routed, Compiled
			);
		},

		"inventory" => {
			let Commands =
				Store::Command::Read(&Path).unwrap_or_default().len();

			let Services =
				Store::Service::Read(&Path).unwrap_or_default().len();

			let Channels =
				Store::Channel::Read(&Path).unwrap_or_default().len();

			let Schemas = Store::Schema::Read(&Path).unwrap_or_default().len();

			let Proxies = Store::Proxy::Read(&Path).unwrap_or_default().len();

			let Conditions =
				Store::Condition::Read(&Path).unwrap_or_default().len();

			let Routes = Store::Route::Read(&Path).unwrap_or_default();

			let Routed =
				Routes.iter().filter(|Each| Each.State == "Routed").count();

			let Stub =
				Routes.iter().filter(|Each| Each.State == "Stub").count();

			let Capabilities =
				Store::Capability::Read(&Path).unwrap_or_default();

			let Compiled =
				Capabilities.iter().filter(|Each| Each.Compiled).count();

			let Features = Store::Feature::Read(&Path).unwrap_or_default();

			let Typed =
				Features.iter().filter(|Each| !Each.Type.is_empty()).count();

			println!("inventory: what VSCode exposes -> what Land has");

			println!(
				"  derived   commands {}  services {}  channels {}  schemas \
				 {}  proxies {}  conditions {}",
				Commands, Services, Channels, Schemas, Proxies, Conditions
			);

			println!(
				"  authored  routes {} ({} routed, {} stub)  capabilities {} \
				 ({} compiled)  features {} ({} typed)",
				Routes.len(),
				Routed,
				Stub,
				Capabilities.len(),
				Compiled,
				Features.len(),
				Typed
			);

			let Route_Pct = if Commands > 0 {
				Routes.len() as f64 * 100.0 / Commands as f64
			} else {
				0.0
			};

			println!(
				"  coverage  routes {:.2}% of commands, capabilities {} of {} \
				 services",
				Route_Pct,
				Capabilities.len(),
				Services
			);
		},

		"state" => State(&Path)?,

		"capabilities" => {
			let Filter = Words.get(1).copied().unwrap_or("").to_lowercase();

			for Each in Store::Capability::Read(&Path)? {
				if !Filter.is_empty()
					&& !Each.Id.to_lowercase().contains(&Filter)
					&& !Each.Feature.to_lowercase().contains(&Filter)
				{
					continue;
				}

				println!(
					"{:<16} compiled={} feature={} tokens={}",
					Each.Id,
					Each.Compiled,
					Each.Feature,
					Each.Tokens.len()
				);
			}
		},

		"capability" => {
			if Words.len() < 2 {
				println!("usage: capability <id>");

				return Ok(());
			}

			let Rows = Store::Capability::Read(&Path)?;

			let Some(One) = Rows.iter().find(|Each| Each.Id == Words[1]) else {
				println!("capability `{}` is absent", Words[1]);

				return Ok(());
			};

			let Rail = Store::Rail::Read(&Path).unwrap_or_default();

			let State = Rail
				.iter()
				.find(|Each| Each.Id == format!("Capability/{}", One.Id))
				.map(|Each| Each.State.clone())
				.unwrap_or_else(|| String::from("absent"));

			let Flag = format!("land_cap_{}", One.Feature);

			let Subscribed = Store::Subscription::Read(&Path)
				.unwrap_or_default()
				.iter()
				.any(|Each| Each.Consumer == "Cfg" && Each.Detail == Flag);

			println!(
				"{} provided_by={} compiled={} feature={} rail={} flag={} \
				 subscribed={} tokens={}",
				One.Id,
				One.Provided_By,
				One.Compiled,
				One.Feature,
				State,
				Flag,
				Subscribed,
				One.Tokens.join(",")
			);
		},

		"compositions" => {
			for Each in Store::Composition::Read(&Path)? {
				println!("{:<16} {}", Each.Id, Each.Capabilities.join(", "));
			}
		},

		"route" => {
			if Words.len() < 2 {
				println!("usage: route <command>");

				return Ok(());
			}

			let Rows = Store::Route::Read(&Path)?;

			let Some(One) = Rows.iter().find(|Each| Each.Command == Words[1])
			else {
				println!("route `{}` is absent", Words[1]);

				return Ok(());
			};

			let Rails = Store::Rail::Read(&Path).unwrap_or_default();

			let Rail = Rails
				.iter()
				.find(|Each| Each.Id == format!("Route/{}", One.Command))
				.map(|Each| Each.State.clone())
				.unwrap_or_else(|| String::from("absent"));

			println!(
				"{} handler={} owner={} capability={} state={} rail={}",
				One.Command,
				One.Handler,
				One.Owner,
				One.Capability,
				One.State,
				Rail
			);
		},

		"routes" => {
			for Each in Store::Route::Read(&Path)? {
				println!(
					"{:<44} {:<18} {:<10} {:<14} {}",
					Each.Command,
					Each.Handler,
					Each.Owner,
					Each.Capability,
					Each.State
				);
			}
		},

		"manifests" => {
			for Each in Store::Manifest::Read(&Path)? {
				println!(
					"{:<16} included {} forbidden {}",
					Each.Composition,
					Each.Included.len(),
					Each.Forbidden.len()
				);
			}
		},

		"commands" => List_Commands(&Path, Words.get(1).copied())?,

		"service" => {
			if Words.len() < 2 {
				println!("usage: service <id>");

				return Ok(());
			}

			let Rows = Store::Service::Read(&Path)?;

			let Found:Vec<_> =
				Rows.iter().filter(|Each| Each.Id == Words[1]).collect();

			if Found.is_empty() {
				println!("service `{}` is absent", Words[1]);
			}

			for Each in Found {
				println!(
					"{} symbol={} side={} dependents={} at {}:{}",
					Each.Id,
					Each.Symbol,
					Each.Side,
					Each.Dependents,
					Each.Module,
					Each.Line.unwrap_or(0)
				);
			}
		},

		"services" => List_Services(&Path, Words.get(1).copied())?,

		"channel" => {
			if Words.len() < 2 {
				println!("usage: channel <id>");

				return Ok(());
			}

			let Rows = Store::Channel::Read(&Path)?;

			let Found:Vec<_> =
				Rows.iter().filter(|Each| Each.Id == Words[1]).collect();

			if Found.is_empty() {
				println!("channel `{}` is absent", Words[1]);
			}

			for Each in Found {
				println!(
					"{} service={} side={} at {}:{}",
					Each.Id,
					Each.Service,
					Each.Side,
					Each.Module,
					Each.Line.unwrap_or(0)
				);
			}
		},

		"channels" => {
			for Each in Store::Channel::Read(&Path)? {
				println!(
					"{:<32} {:<24} {:<8} {}",
					Each.Id, Each.Service, Each.Side, Each.Module
				);
			}
		},

		"conditions" => {
			let Rows = Store::Condition::Read(&Path)?;

			println!("{} condition(s)", Rows.len());

			for Each in Rows.iter().take(12) {
				println!(
					"  {:<18} {}:{}",
					Each.Kind,
					Each.Module,
					Each.Line.unwrap_or(0)
				);
			}
		},

		"proxy" => {
			if Words.len() < 2 {
				println!("usage: proxy <id>");

				return Ok(());
			}

			let Rows = Store::Proxy::Read(&Path)?;

			let Found:Vec<_> =
				Rows.iter().filter(|Each| Each.Id == Words[1]).collect();

			if Found.is_empty() {
				println!("proxy `{}` is absent", Words[1]);
			}

			for Each in Found {
				println!(
					"{} interface={} side={} at {}:{}",
					Each.Id,
					Each.Interface,
					Each.Side,
					Each.Module,
					Each.Line.unwrap_or(0)
				);
			}
		},

		"proxies" => {
			let Rows = Store::Proxy::Read(&Path)?;

			println!("{} proxy(s)", Rows.len());

			for Each in Rows.iter().take(12) {
				println!("  {:<36} {}", Each.Id, Each.Interface);
			}
		},

		"schemas" => {
			let Rows = Store::Schema::Read(&Path)?;

			println!("{} schema record(s)", Rows.len());

			for Each in Rows.iter().take(12) {
				println!("  {:<12} {:<48} {}", Each.Kind, Each.Id, Each.Module);
			}
		},

		"rails" => {
			let Active = Store::Selection::Active(&Path)?;

			let Capabilities = Store::Capability::Read(&Path)?;

			let Compositions = Store::Composition::Read(&Path)?;

			let Routes = Store::Route::Read(&Path)?;

			let Existing = Store::Rail::Read(&Path).unwrap_or_default();

			let (Rails, Touches) = Store::Rail::Reduce(
				&Capabilities,
				&Compositions,
				&Routes,
				&Active.Composition,
				&Existing,
			)?;

			Store::Rail::Write(&Path, &Rails)?;

			Store::Rail::Write_Touches(&Path, &Touches)?;

			let Digest = Store::Model::Digest_Of(
				&Rails
					.iter()
					.map(|Each| format!("{}={}", Each.Id, Each.State))
					.collect::<Vec<_>>()
					.join(";"),
			);

			let Touch_Keys:Vec<String> = Touches
				.iter()
				.map(|Each| format!("{}#{}", Each.Rail, Each.Seq))
				.collect();

			let _ = Store::Reduction::Append(
				&Path,
				"Rail::Reduce",
				&Digest,
				&Touch_Keys,
			);

			println!(
				"{} rail(s), {} touch(es) for {}",
				Rails.len(),
				Touches.len(),
				Active.Composition
			);

			for Each in Rails.iter().filter(|Each| Each.State == "On").take(16)
			{
				println!("  {} = {} #{}", Each.Id, Each.State, Each.Seq);
			}
		},

		"subscriptions" => {
			for Each in Store::Subscription::Read(&Path)? {
				println!(
					"{:<24} {:<32} {:<12} {}",
					Each.Id, Each.Rail, Each.Consumer, Each.Detail
				);
			}
		},

		"touches" => {
			let Rows = Store::Rail::Read_Touches(&Path)?;

			println!("{} touch(es)", Rows.len());

			for Each in Rows.iter().rev().take(16) {
				println!(
					"  {:<44} {} {} #{}",
					Each.Rail, Each.Event, Each.State, Each.Seq
				);
			}
		},

		"select" => {
			if Words.len() < 2 {
				println!("usage: select <composition>");

				return Ok(());
			}

			let Compositions = Store::Composition::Read(&Path)?;

			if !Compositions.iter().any(|Each| Each.Id == Words[1]) {
				println!("composition `{}` is absent", Words[1]);

				return Ok(());
			}

			let mut Rows = Store::Selection::Read(&Path).unwrap_or_default();

			if Rows.is_empty() {
				Rows = Store::Selection::Defaults();
			}

			for Each in Rows.iter_mut() {
				if Each.Id == "Active" {
					Each.Composition = Words[1].to_string();
				}
			}

			Store::Selection::Write(&Path, &Rows)?;

			let Capabilities = Store::Capability::Read(&Path)?;

			let Routes = Store::Route::Read(&Path)?;

			let Existing = Store::Rail::Read(&Path).unwrap_or_default();

			let (Rails, Touches) = Store::Rail::Reduce(
				&Capabilities,
				&Compositions,
				&Routes,
				Words[1],
				&Existing,
			)?;

			Store::Rail::Write(&Path, &Rails)?;

			Store::Rail::Write_Touches(&Path, &Touches)?;

			let Digest = Store::Model::Digest_Of(
				&Rails
					.iter()
					.map(|Each| format!("{}={}", Each.Id, Each.State))
					.collect::<Vec<_>>()
					.join(";"),
			);

			let Touch_Keys:Vec<String> = Touches
				.iter()
				.map(|Each| format!("{}#{}", Each.Rail, Each.Seq))
				.collect();

			let _ = Store::Reduction::Append(
				&Path,
				"Rail::Reduce",
				&Digest,
				&Touch_Keys,
			);

			println!(
				"selected {} · {} rail(s), {} touch(es)",
				Words[1],
				Rails.len(),
				Touches.len()
			);
		},

		"emulate" => {
			let Rails = Store::Rail::Read(&Path).unwrap_or_default();

			let Subscriptions =
				Store::Subscription::Read(&Path).unwrap_or_default();

			println!("cfg flags:");

			print!("{}", Store::Emit::Cfg_Flags_From(&Rails, &Subscriptions));

			for Each in
				Rails.iter().filter(|Each| Each.Id.starts_with("Route/"))
			{
				println!(
					"route {:<44} {}",
					Each.Id.trim_start_matches("Route/"),
					Each.State
				);
			}
		},

		"eval" => {
			if Words.len() < 2 {
				println!("usage: eval <key>  (Element name, or Family/Id)");

				return Ok(());
			}

			println!("{}", Store::Eval::Fn(&Path, &Words[1..].join("/"))?);
		},

		"keys" => {
			let Rows = Store::Keys::Read(&Path).unwrap_or_default();

			let Filter = Words.get(1).copied().unwrap_or("").to_lowercase();

			if Filter.is_empty() {
				let mut Families:std::collections::BTreeMap<String, usize> =
					std::collections::BTreeMap::new();

				for Each in &Rows {
					*Families.entry(Each.Family.clone()).or_insert(0) += 1;
				}

				println!(
					"{} key(s) in {} families",
					Rows.len(),
					Families.len()
				);

				for (Family, Count) in Families {
					println!("  {:<14} {}", Family, Count);
				}
			} else {
				let Hits:Vec<_> = Rows
					.iter()
					.filter(|Each| Each.Family.to_lowercase().contains(&Filter))
					.collect();

				println!("{} key(s) in family `{}`", Hits.len(), Words[1]);

				for Each in Hits.iter().take(40) {
					println!(
						"  {:<14} {:<44} {}",
						Each.Family, Each.Id, Each.Source
					);
				}
			}
		},

		"key" => {
			if Words.len() < 2 {
				println!("usage: key <needle>");

				return Ok(());
			}

			let Needle = Words[1].to_lowercase();

			let Rows = Store::Keys::Read(&Path).unwrap_or_default();

			let Hits:Vec<_> = Rows
				.iter()
				.filter(|Each| Each.Id.to_lowercase().contains(&Needle))
				.collect();

			println!("{} key(s) matching `{}`", Hits.len(), Words[1]);

			for Each in Hits.iter().take(40) {
				println!(
					"  {:<14} {:<44} {}",
					Each.Family, Each.Id, Each.Source
				);
			}
		},

		"holes" => {
			let Features:Vec<_> = Store::Feature::Read(&Path)?
				.into_iter()
				.filter(|Each| Each.Type.is_empty())
				.collect();

			let Stubs:Vec<_> = Store::Route::Read(&Path)?
				.into_iter()
				.filter(|Each| Each.State == "Stub")
				.collect();

			let Uncompiled:Vec<_> = Store::Capability::Read(&Path)?
				.into_iter()
				.filter(|Each| !Each.Compiled)
				.collect();

			println!(
				"holes: {} feature type hole(s), {} stub route(s), {} \
				 uncompiled capability(ies)",
				Features.len(),
				Stubs.len(),
				Uncompiled.len()
			);

			for Each in &Features {
				println!(
					"  feature      {} type=hole (no VSCode declaration named \
					 it)",
					Each.Id
				);
			}

			for Each in &Stubs {
				println!(
					"  route        {} state=Stub (no handler)",
					Each.Command
				);
			}

			for Each in &Uncompiled {
				println!(
					"  capability   {} compiled=false (no feature flag)",
					Each.Id
				);
			}
		},

		"checks" => {
			let Rows = Store::Check::Read(&Path).unwrap_or_default();

			println!("{} check(s)", Rows.len());

			for Each in Rows {
				println!(
					"{:<28} {:<10} {:<36} {}",
					Each.Id, Each.Severity, Each.Subject, Each.Message
				);
			}
		},

		"cascade" => {
			let Steps = Store::Cascade::Run(&Path)?;

			if Steps.is_empty() {
				println!("cascade: at fixed point (no new reductions)");
			} else {
				println!("cascade: {} step(s)", Steps.len());

				for Each in Steps {
					println!("  {}", Each);
				}
			}
		},

		"check" => {
			let Diagnostics = Store::Check::Run(&Path)?;

			if Diagnostics.is_empty() {
				println!("ok: checks passed");
			} else {
				for Each in &Diagnostics {
					println!(
						"{}[{}]: {} at {}",
						Each.Severity.to_lowercase(),
						Each.Check,
						Each.Message,
						Each.Subject
					);
				}

				println!("{} diagnostic(s)", Diagnostics.len());
			}
		},

		"diagnostics" => {
			let Rows = Store::Check::Read_Diagnostics(&Path)?;

			println!("{} diagnostic(s)", Rows.len());

			for Each in &Rows {
				println!(
					"{}[{}]: {} at {}",
					Each.Severity.to_lowercase(),
					Each.Check,
					Each.Message,
					Each.Subject
				);
			}
		},

		"reduction" => {
			if Words.len() < 2 {
				println!("usage: reduction <reducer>");

				return Ok(());
			}

			let Rows:Vec<_> = Store::Reduction::Read(&Path)?
				.into_iter()
				.filter(|Each| Each.Reducer == Words[1])
				.collect();

			if Rows.is_empty() {
				println!(
					"reducer `{}` has no reduction yet (reducers)",
					Words[1]
				);
			}

			for Each in Rows.iter().rev().take(8) {
				let Short:String =
					Each.Output_Digest.chars().take(12).collect();

				println!(
					"{} #{} digest={} touches={} [{}]",
					Each.Reducer,
					Each.Seq,
					Short,
					Each.Touches.len(),
					Each.Touches
						.iter()
						.take(4)
						.cloned()
						.collect::<Vec<_>>()
						.join(", ")
				);
			}
		},

		"reductions" => {
			let Rows = Store::Reduction::Read(&Path)?;

			println!("{} reduction(s)", Rows.len());

			for Each in Rows.iter().rev().take(12) {
				println!(
					"  {:<20} #{} {} touch(es) {}",
					Each.Reducer,
					Each.Seq,
					Each.Touches.len(),
					Each.Output_Digest.chars().take(12).collect::<String>()
				);
			}
		},

		"reducers" => {
			let Rows = Store::Reducer::Read(&Path).unwrap_or_default();

			for Each in Rows {
				println!(
					"{:<30} {:<10} {:<8} reads {:<64} writes {}",
					Each.Id,
					Each.Element,
					Each.Kind,
					Each.Reads.join(","),
					Each.Writes.join(",")
				);
			}
		},

		"feature" => {
			if Words.len() < 2 {
				println!("usage: feature <id>");

				return Ok(());
			}

			let Rows = Store::Feature::Read(&Path).unwrap_or_default();

			let Some(One) = Rows.iter().find(|Each| Each.Id == Words[1]) else {
				println!("feature `{}` is absent", Words[1]);

				return Ok(());
			};

			let Rails = Store::Rail::Read(&Path).unwrap_or_default();

			let States:Vec<String> = One
				.Rails
				.iter()
				.map(|Rail| {
					let State = Rails
						.iter()
						.find(|Each| Each.Id == *Rail)
						.map(|Each| Each.State.clone())
						.unwrap_or_else(|| String::from("absent"));

					format!("{}={State}", Rail)
				})
				.collect();

			println!(
				"{} element={} capability={} reducer={} macro={} checks={} \
				 type={} rails=[{}]",
				One.Id,
				One.Element,
				One.Capability,
				One.Reducer,
				One.Macro,
				One.Checks.join(","),
				if One.Type.is_empty() { "hole" } else { &One.Type },
				States.join(", ")
			);
		},

		"features" => {
			let Filter = Words.get(1).copied().unwrap_or("").to_lowercase();

			let Rows = Store::Feature::Read(&Path).unwrap_or_default();

			for Each in Rows {
				if !Filter.is_empty()
					&& !Each.Id.to_lowercase().contains(&Filter)
					&& !Each.Element.to_lowercase().contains(&Filter)
				{
					continue;
				}

				println!(
					"{:<16} {:<10} capability={} reducer={} macro={} \
					 checks={} type={} rails={}",
					Each.Id,
					Each.Element,
					Each.Capability,
					Each.Reducer,
					Each.Macro,
					Each.Checks.join(","),
					if Each.Type.is_empty() { "hole" } else { &Each.Type },
					Each.Rails.join(",")
				);
			}
		},

		"reduce" => {
			if Words.len() < 2 {
				println!("usage: reduce <reducer> (reducers)");

				return Ok(());
			}

			match Store::Reducer::Run(&Path, Words[1]) {
				Ok(Message) => println!("{Message}"),

				Err(Why) => println!("refused: {Why}"),
			}
		},

		"condense" => {
			if Words.len() < 2 {
				println!("usage: condense <Element|all> [predicate]");

				return Ok(());
			}

			let Element = Words[1];

			let Predicate = match Words.len() > 2 {
				true => Words[2..].join(" "),

				false => {
					format!(
						"condense {Element}: projections regenerated from the \
						 store"
					)
				},
			};

			crate::REPL::Condense::Fn(&Path, Element, &Predicate)?;
		},

		"commit" => {
			match Words.get(1).copied() {
				Some("on") => {
					CommitREPL::Enable(Commit);

					println!(
						"commitrepl on - project output commits with git2 \
						 (Store <Store@Editor.Land>)"
					);
				},

				Some("off") => {
					CommitREPL::Disable(Commit);

					println!("commitrepl off");
				},

				Some("status") | None => {
					let State = match Commit.Enabled {
						true => "on",

						false => "off",
					};

					println!(
						"commitrepl {State} - dev-only, commits the files a \
						 project run wrote"
					);
				},

				Some(Other) => {
					println!("usage: commit on|off|status (got `{Other}`)");
				},
			}
		},

		"project" => {
			if Words.len() < 2 {
				println!(
					"usage: project <Element|all>  (Mountain, Cocoon, Wind, \
					 Sky, Maintain, Store)"
				);

				return Ok(());
			}

			let Root = crate::Runtime::Root::Resolve::Fn()
				.map_err(|_| String::from("resolve the Land root"))?;

			let Dir = match Words[1] {
				"Store" => Root.join("Shared").join("Store"),

				"all" | "All" => Root.clone(),

				Other => Root.join("Element").join(Other),
			};

			let Files = Store::Projector::Fn(&Path, Words[1], &Dir)?;

			println!("project {} → {} file(s)", Words[1], Files.len());

			for At in &Files {
				println!("  {}", At.display());
			}

			if Commit.Enabled {
				let Message =
					format!("project({}): {} file(s)", Words[1], Files.len());

				match CommitREPL::Files(&Files, &Message) {
					Ok(Lines) => {
						for Each in Lines {
							println!("{Each}");
						}
					},

					Err(Why) => println!("commitrepl: {Why}"),
				}
			}
		},

		"verify" => {
			if Words.len() < 3 {
				println!("usage: verify <composition> <binary>");

				return Ok(());
			}

			let Given = std::path::PathBuf::from(Words[2]);

			let Binary = if Given.is_absolute() {
				Given
			} else {
				crate::Runtime::Root::Resolve::Fn()
					.map_err(|_| String::from("resolve the Land root"))?
					.join(Given)
			};

			let (Clean, Text) = Store::Verifier::Fn(&Path, Words[1], &Binary)?;

			println!("{Text}");

			if !Clean {
				println!("verify: refused");
			}
		},

		"manifest" => {
			if Words.len() < 2 {
				println!("usage: manifest <composition>");

				return Ok(());
			}

			let Capabilities = Store::Capability::Read(&Path)?;

			let Compositions = Store::Composition::Read(&Path)?;

			let Routes = Store::Route::Read(&Path)?;

			let Some(Composition) =
				Compositions.iter().find(|Each| Each.Id == Words[1])
			else {
				println!("composition `{}` is absent", Words[1]);

				return Ok(());
			};

			let (Rails, _) = Store::Rail::Reduce(
				&Capabilities,
				&Compositions,
				&Routes,
				&Composition.Id,
				&[],
			)?;

			let Manifest = Store::Manifest::Derive_From_Rails(
				Composition,
				&Rails,
				&Capabilities,
				&Routes,
			);

			println!(
				"manifest {} · included {} forbidden {}",
				Manifest.Composition,
				Manifest.Included.len(),
				Manifest.Forbidden.len()
			);

			for Each in Manifest.Included.iter().take(8) {
				println!("  included  {Each}");
			}

			for Each in Manifest.Forbidden.iter().take(12) {
				println!("  forbidden {Each}");
			}
		},

		"diff" => {
			let Active = Store::Selection::Active(&Path)?;

			let Capabilities = Store::Capability::Read(&Path)?;

			let Compositions = Store::Composition::Read(&Path)?;

			let Routes = Store::Route::Read(&Path)?;

			let Rails = Store::Rail::Read(&Path).unwrap_or_default();

			let (Expected, _) = Store::Rail::Reduce(
				&Capabilities,
				&Compositions,
				&Routes,
				&Active.Composition,
				&Rails,
			)?;

			let mut Drift = 0;

			for One in &Expected {
				match Rails.iter().find(|Each| Each.Id == One.Id) {
					Some(Found) if Found.State == One.State => {},

					Some(Found) => {
						println!(
							"~ {} {} -> {}",
							One.Id, Found.State, One.State
						);

						Drift += 1;
					},

					None => {
						println!("+ {} {}", One.Id, One.State);

						Drift += 1;
					},
				}
			}

			let Manifests = Store::Manifest::Read(&Path).unwrap_or_default();

			if let Some(Composition) =
				Compositions.iter().find(|Each| Each.Id == Active.Composition)
			{
				let (Fresh, _) = Store::Rail::Reduce(
					&Capabilities,
					&Compositions,
					&Routes,
					&Composition.Id,
					&[],
				)?;

				let Expected_Manifest = Store::Manifest::Derive_From_Rails(
					Composition,
					&Fresh,
					&Capabilities,
					&Routes,
				);

				match Manifests
					.iter()
					.find(|Each| Each.Composition == Composition.Id)
				{
					Some(Found) if *Found == Expected_Manifest => {},

					_ => {
						println!("~ manifest {} stale", Composition.Id);

						Drift += 1;
					},
				}
			}

			let Stored = Store::Keys::Read(&Path).unwrap_or_default();

			let Derived = Store::Keys::Collect(&Path).unwrap_or_default();

			let Stored_Keys:std::collections::BTreeSet<String> =
				Stored.iter().map(|Each| Each.Key()).collect();

			let Derived_Keys:std::collections::BTreeSet<String> =
				Derived.iter().map(|Each| Each.Key()).collect();

			let Key_Drift =
				Stored_Keys.symmetric_difference(&Derived_Keys).count();

			if Key_Drift > 0 {
				println!("~ keys drift {} (missing or stale keys)", Key_Drift);

				Drift += Key_Drift;
			}

			println!("diff {}: {} drift(s)", Active.Composition, Drift);
		},

		"requirements" => {
			let Filter = Words.get(1).copied().unwrap_or("").to_lowercase();

			let Rows:Vec<_> = Store::Requirement::Read(&Path)?
				.into_iter()
				.filter(|Each| {
					Filter.is_empty()
						|| Each.Element.to_lowercase().contains(&Filter)
						|| Each.Id.to_lowercase().contains(&Filter)
						|| Each.Status.to_lowercase().contains(&Filter)
				})
				.collect();

			println!("{} requirement(s)", Rows.len());

			for Each in &Rows {
				println!(
					"{:<32} {:<8} {:<24} {:<48} {}",
					Each.Id,
					Each.Status,
					Each.Predicate,
					Each.Subject,
					Each.Gate
				);
			}
		},

		"receipts" => {
			let Filter = Words.get(1).copied().unwrap_or("").to_lowercase();

			let Rows:Vec<_> = Store::Receipt::Read(&Path)?
				.into_iter()
				.filter(|Each| {
					Filter.is_empty()
						|| Each.Element.to_lowercase().contains(&Filter)
						|| Each.Rule.to_lowercase().contains(&Filter)
						|| Each.Verdict.to_lowercase().contains(&Filter)
				})
				.collect();

			println!("{} receipt(s)", Rows.len());

			for Each in Rows.iter().rev().take(16) {
				let Short:String = Each.Output.chars().take(12).collect();

				println!(
					"{:<10} {:<32} {:<22} {:<12} {:<10} {}",
					Each.Element,
					Each.Id,
					Each.Rule,
					Short,
					Each.Verdict,
					Each.Gate
				);
			}
		},

		"selection" => {
			let Rows = Store::Selection::Read(&Path).unwrap_or_default();

			for Each in Rows {
				println!(
					"{} composition={} destination={}",
					Each.Id, Each.Composition, Each.Destination
				);
			}
		},

		"uses" => {
			println!("{} use door(s)", 1);

			println!(
				"  {} → module Use_ast_grep crate={} tool={}",
				crate::Uses::Use_ast_grep::TOOL,
				crate::Uses::Use_ast_grep::CRATE,
				crate::Uses::Use_ast_grep::TOOL
			);
		},

		"needs" => {
			let Rows = Store::Need::Read(&Path).unwrap_or_default();

			println!("{} need(s)", Rows.len());

			for Each in &Rows {
				println!(
					"  {:<14} use={} reason={} gate={}",
					Each.Tool, Each.Use, Each.Reason, Each.Gate
				);
			}
		},

		"aliases" => {
			for (Capability, Types) in Store::Feature::Type_Aliases {
				println!("{:<16} → {}", Capability, Types.join(", "));
			}
		},

		"type" => {
			if Words.len() < 2 {
				println!("usage: type <Name>");

				return Ok(());
			}

			crate::Code::Eval(
				&Path,
				&format!("type {}", Words[1..].join(" ")),
			)?;
		},

		"walk" => {
			if Words.len() < 2 {
				println!("usage: walk <Name>");

				return Ok(());
			}

			crate::Code::Eval(
				&Path,
				&format!("walk {}", Words[1..].join(" ")),
			)?;
		},

		"machines" => {
			for Each in Store::Machine::Read(&Path)? {
				println!(
					"{}: {} --{}--> {} (guard {})",
					Each.Machine, Each.From, Each.Event, Each.To, Each.Guard
				);
			}
		},

		"statefamilies" => {
			let Filter = Words
				.get(1)
				.map(|Each| Each.to_lowercase())
				.unwrap_or_default();

			let mut Count = 0usize;

			for Each in Store::StateFamily::Read(&Path)? {
				let Haystack =
					format!("{} {}", Each.Name, Each.Module).to_lowercase();

				if Filter.is_empty() || Haystack.contains(&Filter) {
					Count += 1;

					println!(
						"{} {}:{} [{}]",
						Each.Name,
						Each.Module,
						Each.Line,
						Each.Members.join(",")
					);
				}
			}

			println!("{Count} state family(ies)");
		},

		"events" => {
			let Filter = Words
				.get(1)
				.map(|Each| Each.to_lowercase())
				.unwrap_or_default();

			let mut Count = 0usize;

			for Each in Store::Event::Read(&Path)? {
				if Filter.is_empty()
					|| Each.Service.to_lowercase().contains(&Filter)
				{
					Count += 1;

					println!(
						"{} {}:{} {}",
						Each.Service, Each.Name, Each.Module, Each.Line
					);
				}
			}

			println!("{Count} event(s)");
		},

		"notice" => {
			let Root = Path
				.parent()
				.and_then(|Each| Each.parent())
				.map(|Each| Each.to_path_buf());

			let Some(Root) = Root else {
				println!("notice: store path has no Land root");

				return Ok(());
			};

			let Filter = Words.get(1).map(|Each| Each.to_lowercase());

			for (Element, Needs) in Notices(&Root) {
				if let Some(Want) = &Filter {
					if !Element.to_lowercase().contains(Want) {
						continue;
					}
				}

				let Borrowed:Vec<Store::Poll::Need> = Needs
					.iter()
					.map(|(From, Kind)| Store::Poll::Need {
						From:From.as_str(),

						Kind:Kind.as_str(),

						Variant:"",
					})
					.collect();

				let Verdict = match Store::Poll::Fn(&Path, &Borrowed) {
					Ok(One) if One.Ready => String::from("Ready"),

					Ok(One) => format!("Waiting: {}", One.Waiting.join(", ")),

					Err(Why) => format!("refused: {Why}"),
				};

				let List = Needs
					.iter()
					.map(|(From, Kind)| format!("{From}/{Kind}"))
					.collect::<Vec<_>>()
					.join(", ");

				println!("{Element} needs=[{List}] {Verdict}");
			}
		},

		"chain" => {
			let Root = Path
				.parent()
				.and_then(|Each| Each.parent())
				.map(|Each| Each.to_path_buf());

			if let Some(Root) = Root {
				for (Element, Needs) in Notices(&Root) {
					let Borrowed:Vec<Store::Poll::Need> = Needs
						.iter()
						.map(|(From, Kind)| Store::Poll::Need {
							From:From.as_str(),

							Kind:Kind.as_str(),

							Variant:"",
						})
						.collect();

					let Verdict = match Store::Poll::Fn(&Path, &Borrowed) {
						Ok(One) if One.Ready => String::from("Ready"),

						Ok(One) => {
							format!("Waiting: {}", One.Waiting.join(", "))
						},

						Err(Why) => format!("refused: {Why}"),
					};

					let List = Needs
						.iter()
						.map(|(From, Kind)| format!("{From}/{Kind}"))
						.collect::<Vec<_>>()
						.join(", ");

					println!("{Element} -> [{List}] : {Verdict}");
				}
			}
		},

		"env" => {
			let Filter = Words
				.get(1)
				.map(|Each| Each.to_lowercase())
				.unwrap_or_default();

			let mut Count = 0usize;

			for Each in Store::Env::Read(&Path)? {
				if Filter.is_empty()
					|| Each.Key.to_lowercase().contains(&Filter)
				{
					Count += 1;

					println!(
						"{} [{}] = {} {} {}",
						Each.Key,
						Each.Profiles.join(","),
						Each.Value,
						Each.Verdict,
						Each.Reader
					);
				}
			}

			println!("{Count} env key(s)");
		},

		"rounds" => {
			for Each in Store::Round::Read(&Path)? {
				let Input:String = Each.Input.chars().take(12).collect();

				let State:String = Each.State.chars().take(12).collect();

				println!(
					"round {} input={Input} state={State} settled={}",
					Each.Round, Each.Settled
				);
			}
		},

		"explore" => {
			let Root = Path
				.parent()
				.and_then(|Each| Each.parent())
				.map(|Each| Each.to_path_buf());

			if let Some(Root) = Root {
				for (Element, Needs) in Notices(&Root) {
					let Borrowed:Vec<Store::Poll::Need> = Needs
						.iter()
						.map(|(From, Kind)| Store::Poll::Need {
							From:From.as_str(),

							Kind:Kind.as_str(),

							Variant:"",
						})
						.collect();

					let Verdict = match Store::Poll::Fn(&Path, &Borrowed) {
						Ok(One) if One.Ready => String::from("Ready"),

						Ok(One) => {
							format!("Waiting: {}", One.Waiting.join(", "))
						},

						Err(Why) => format!("refused: {Why}"),
					};

					let List = Needs
						.iter()
						.map(|(From, Kind)| format!("{From}/{Kind}"))
						.collect::<Vec<_>>()
						.join(", ");

					println!("{Element} -> [{List}] : {Verdict}");
				}
			}

			let Row = Store::Round::Advance(&Path)?;

			let Input:String = Row.Input.chars().take(12).collect();

			let State:String = Row.State.chars().take(12).collect();

			println!(
				"round {} input={Input} state={State} settled={}",
				Row.Round, Row.Settled
			);
		},

		"land" => {
			if Words.len() < 2 {
				println!("usage: land <path> [note...]");

				return Ok(());
			}

			let Root = Path
				.parent()
				.and_then(|Each| Each.parent())
				.map(|Each| Each.to_path_buf());

			let Some(Root) = Root else {
				println!("land: store path has no Land root");

				return Ok(());
			};

			let At = std::path::Path::new(Words[1]);

			let Absolute = if At.is_absolute() {
				At.to_path_buf()
			} else {
				Root.join(At)
			};

			if !Absolute.is_file() {
				println!("land: no such file {}", Absolute.display());

				return Ok(());
			}

			let Note = if Words.len() > 2 {
				Words[2..].join(" ")
			} else {
				String::from("landed edit")
			};

			let Today = chrono::Utc::now().format("%Y-%m-%d").to_string();

			let Relative = Absolute
				.strip_prefix(&Root)
				.unwrap_or(&Absolute)
				.display()
				.to_string();

			match Store::Change::Landed(
				&Path,
				&Root,
				&Relative,
				"unrecorded",
				&Note,
				"cargo test -p Build",
				"landed",
				&Today,
			) {
				Ok(_) => println!("land: recorded {Relative}"),

				Err(Why) => println!("land: {Why}"),
			}
		},

		"references" => {
			let Filter = Words.get(1).cloned();

			for Each in Store::Reference::Read(&Path)? {
				if let Some(Filter) = &Filter {
					if &Each.Family != Filter {
						continue;
					}
				}

				println!(
					"{} {} [{}] family={}",
					Each.Id,
					Each.Source,
					Each.Concepts.join(","),
					Each.Family
				);
			}
		},

		"reference" => {
			let Some(Id) = Words.get(1) else {
				println!("usage: reference <id>");

				return Ok(());
			};

			match Store::Reference::Read(&Path)?
				.into_iter()
				.find(|Each| Each.Id == *Id)
			{
				Some(Each) => println!(
					"{} source={} concepts={} family={}",
					Each.Id,
					Each.Source,
					Each.Concepts.join(", "),
					Each.Family
				),

				None => println!("reference: '{Id}' is absent"),
			}
		},

		"digest" => {
			let Some(Name) = Words.get(1) else {
				println!("usage: digest <Family>");

				return Ok(());
			};

			match Store::Family::Table_Digest(&Path, Name) {
				Ok(Digest) if Digest.is_empty() => {
					println!("digest: {Name} has no rows");
				}

				Ok(Digest) => println!("{Name} {Digest}"),

				Err(Why) => println!("digest: {Why}"),
			}
		},

		"families" => {
			for One in Store::Family::All() {
				let Mode = match One.Keys {
					Store::Family::Keys_Mode::Full => "Full",

					Store::Family::Keys_Mode::Summary => "Summary",

					Store::Family::Keys_Mode::None => "None",
				};

				println!(
					"{} title={} rows={} keys={Mode}",
					One.Name,
					One.Title,
					(One.Count)(&Path).unwrap_or(0)
				);
			}
		},

		"family" => {
			let Some(Name) = Words.get(1) else {
				println!("usage: family <Name>");

				return Ok(());
			};

			match Store::Family::All()
				.iter()
				.find(|Each| Each.Name == &Name[..])
			{
				Some(One) => {
					let Mode = match One.Keys {
						Store::Family::Keys_Mode::Full => "Full",

						Store::Family::Keys_Mode::Summary => "Summary",

						Store::Family::Keys_Mode::None => "None",
					};

					println!(
						"family {} schema={} title={} check={} keys={Mode} rows={}",
						One.Name,
						One.Schema,
						One.Title,
						One.Check,
						(One.Count)(&Path).unwrap_or(0)
					);

					println!("  subject: {}", One.Subject);

					println!("  fields: {}", One.Fields.join(", "));

					println!("  reads: {}", One.Reads.join(", "));

					println!("  message: {}", One.Message);
				}

				None => println!("family: '{Name}' is unknown"),
			}
		},

		"advance" => {
			if Words.len() < 5 {
				println!("usage: advance <machine> <from> <event>");

				return Ok(());
			}

			let Rows = Store::Machine::Read(&Path)?;

			match Store::Machine::Advance(&Rows, Words[1], Words[2], Words[3]) {
				Ok(To) => {
					println!("{}:{} --{}--> {To}", Words[1], Words[2], Words[3])
				},

				Err(Why) => println!("refused: {Why}"),
			}
		},

		"machine" => Machine(&Path, &Words)?,

		"plans" => {
			for Each in Store::Plan::Read(&Path)? {
				println!(
					"{:<16} {:<24} {} {}",
					Each.Id, Each.Schema, Each.Digest, Each.Revision
				);
			}
		},

		"changes" => {
			let Filter = Words.get(1).copied().unwrap_or_default();

			let Rows:Vec<Store::Change::Type> = Store::Change::Read(&Path)?
				.into_iter()
				.filter(|Each| {
					Filter.is_empty() || Each.Path.starts_with(Filter)
				})
				.collect();

			println!("{} change(s)", Rows.len());

			for Each in Rows.iter().take(12) {
				println!(
					"  {:<48} {} {}",
					Each.Path, Each.Predicate, Each.Verdict
				);
			}
		},

		"telemetry" => {
			match Words.get(1).copied() {
				Some("on") => {
					REPL::Telemetry::Set(true);

					println!("telemetry on · {}", REPL::Telemetry::Endpoint());
				},

				Some("off") => {
					REPL::Telemetry::Set(false);

					println!("telemetry off");
				},

				Some("status") | None => {
					let State = match REPL::Telemetry::Enabled() {
						true => "on",

						false => "off",
					};

					let (Sent, Failed) = REPL::Telemetry::Stats();

					println!(
						"telemetry {} · {} · sent {} failed {}",
						State,
						REPL::Telemetry::Endpoint(),
						Sent,
						Failed
					);
				},

				Some("endpoint") => {
					match Words.get(2).copied() {
						Some(URL) => {
							match REPL::Telemetry::Set_Endpoint(URL) {
								Ok(()) => {
									println!(
										"telemetry endpoint {}",
										REPL::Telemetry::Endpoint()
									)
								},

								Err(Why) => {
									println!(
										"telemetry endpoint refused: {Why}"
									)
								},
							}
						},

						None => println!("usage: telemetry endpoint <url>"),
					}
				},

				Some(Other) => {
					println!(
						"usage: telemetry on|off|status|endpoint (got \
						 `{Other}`)"
					)
				},
			}
		},

		Other => println!("unknown command `{Other}`; type `help`"),
	}

	Ok(())
}

mod Commands {

	StoreNotice::Emergent! {
		Closed_Forms {
			Observe(
				"state" => "counts: facts, model, machines, manifests",

				"inventory" => "what VSCode exposes (derived facts) vs what Land implements (routes/capabilities/features)",

				"ipc" => "IPC surface: channels, proxies, services, routes",

				"errors" => "tailored error contracts per boundary (id, kind, code, when, recovery)",

				"position" => "derived position: derived vs modelled vs implemented per family",

				"exits" => "terminal states: every exit boundary with owner, kind, trigger, code",

				"terminal" => "one terminal state: terminal <id>",

				"capabilities" => "Store::Capability rows (compiled/feature/tokens), optional filter",

				"capability" => "one capability with its rail state, flag and subscription",

				"compositions" => "Store::Composition rows",

				"routes" => "Store::Route rows",

				"route" => "one route with its rail state",

				"manifests" => "Store::Manifest rows",

				"manifest" => "expected manifest from rails (included/forbidden)",

				"commands" => "derived VSCode commands (optional substring)",

				"services" => "derived VSCode services",

				"service" => "one service (symbol, side, dependents, module:line)",

				"channels" => "derived VSCode channels",

				"channel" => "one channel (service, side, module:line)",

				"conditions" => "derived VSCode conditions",

				"proxies" => "derived VSCode proxies",

				"proxy" => "one proxy (interface, side, module:line)",

				"schemas" => "derived VSCode declarations",

				"machines" => "Store::Machine transitions",

				"statefamilies" => "Store::StateFamily rows: name, module:line, members (optional filter)",

				"events" => "Store::Event rows: service, name, module:line (optional service filter)",

				"notice" => "Notice! declarations: element, needs, readiness (optional element filter)",

				"chain" => "the Rest -> Sky -> Mountain notice chain with readiness",

				"env" => "Store::Env rows: key, profiles, value (optional key filter)",

				"rounds" => "Store::Round rows: round, input digest, state hash, settled",

				"explore" => "poll every Notice, then run one round (Round::Advance)",

				"land" => "record a landed edit: land <path> [note...] (Change::Landed, After computed)",

				"references" => "Store::Reference rows: id, source, concepts, family (optional family filter)",

				"digest" => "one family's canonical table digest: digest <Family>",

				"families" => "every family descriptor: name, title, rows, keys mode",

				"family" => "one family descriptor: family <Name>",

				"reference" => "one Store::Reference row: reference <id>",

				"subscriptions" => "Store::Subscription rows",

				"touches" => "rail touch journal",

				"emulate" => "cfg flags + route rails the build would use",

				"reducers" => "Store::Reducer rows (id, element, kind, reads, writes)",

				"features" => "Store::Feature rows, optional filter",

				"feature" => "one feature with its rails resolved to states",

				"code" => "typed code mode (type/member/hole/schema/meaning/feature/when/land/walk)",

				"type" => "one VSCode declaration (members, extends, holes)",

				"aliases" => "capability -> VSCode type aliases used by Feature::Derive",

				"needs" => "Store::Need rows: tool -> single Use door, reason, gate",

				"uses" => "sealed Use! wrapper modules (the only door to a tool)",

				"walk" => "meaning walk over Store::Schema (type -> members/extends -> types)",

				"selection" => "Store::Selection rows (active composition, destination)",

				"diff" => "rails + manifest + keys drift against the reducer",

				"checks" => "Store::Check rows (id, severity, subject, message)",

				"diagnostics" => "last diagnostics",

				"reductions" => "reducer event journal",

				"reduction" => "reductions for one reducer (seq, digest, touches)",

				"requirements" => "Store::Requirement rows, optional filter",

				"receipts" => "Store::Receipt rows, optional filter",

				"keys" => "Store::Keys rows (derived key space: families + counts)",

				"key" => "keys whose id contains the needle (any family)",

				"eval" => "the value behind a key: Element[/family] or Family/Id",

				"holes" => "unresolved model items: type holes, stub routes, uncompiled capabilities",

				"plans" => "Store::Plan rows",

				"changes" => "Store::Change journal (optional path prefix)",

				"watch" => "new store rows since the last watch",

				"telemetry" => "OTLP traces + logs for this REPL session (on|off|status)",

				"help" => "this table",

				"quit" => "leave the REPL",

				"exit" => "leave the REPL",
			),

			Reduce(
				"rails" => "reduce rails for the active selection (writes rails + touches)",

				"select" => "switch the active composition, reduce rails",

				"advance" => "pure machine advance",

				"machine" => "machine add <machine> <from> <event> <to> <guard>",

				"reduce" => "run a registered reducer (Store::Reducer::Run)",

				"cascade" => "run reducers to fixed point (Rail -> Manifest -> Feature -> Check)",

				"check" => "run the checks (compiler-style diagnostics)",
			),

			Write(
				"project" => "render Element Model projections from the store (+ receipt)",

				"commit" => "CommitREPL: dev-only auto-commit of project output with git2 (on|off|status)",

				"condense" => "regenerate one Element's projections, record Change rows, commit the changed files",

				"verify" => "artefact gate: manifest vs binary (+ receipt)",

				"publish" => "generate the viewer container's Dockerfile and .dockerignore",

				"run publish" => "build the viewer image and start it (docker)",
			),
		}
	}
}

/// The Notice! declarations in Element/*/Source/Library.rs: (Element, needs).
fn Notices(Root:&std::path::Path) -> Vec<(String, Vec<(String, String)>)> {
	let mut Out:Vec<(String, Vec<(String, String)>)> = Vec::new();

	let Ok(Entries) = std::fs::read_dir(Root.join("Element")) else {
		return Out;
	};

	for Entry in Entries.flatten() {
		let At = Entry.path().join("Source").join("Library.rs");

		let Ok(Text) = std::fs::read_to_string(&At) else {
			continue;
		};

		let Some(Start) = Text.find("StoreNotice::Notice!") else {
			continue;
		};

		let Rest = &Text[Start..];

		let Some(End) = Rest.find('}') else {
			continue;
		};

		let Block = &Rest[..End];

		let Element = Block
			.find("Element:")
			.and_then(|Open| {
				let After = &Block[Open + "Element:".len()..];

				let First = After.find('"')?;

				let Last = After[First + 1..].find('"')?;

				Some(After[First + 1..First + 1 + Last].to_string())
			})
			.unwrap_or_default();

		if Element.is_empty() {
			continue;
		}

		let mut Needs:Vec<(String, String)> = Vec::new();

		if let Some(Open) = Block.find("Needs:") {
			let Inside = &Block[Open..];

			if let Some(Close) = Inside.find(']') {
				let mut List = &Inside[..Close];

				while let Some(Paren) = List.find('(') {
					let After = &List[Paren + 1..];

					let Some(Comma) = After.find(',') else {
						break;
					};

					let From = After[..Comma].trim().trim_matches('"').to_string();

					let After_From = &After[Comma + 1..];

					let Some(Close_Paren) = After_From.find(')') else {
						break;
					};

					let Kind = After_From[..Close_Paren]
						.trim()
						.trim_matches('"')
						.to_string();

					Needs.push((From, Kind));

					List = &After_From[Close_Paren..];
				}
			}
		}

		Out.push((Element, Needs));
	}

	Out.sort_by(|A, B| A.0.cmp(&B.0));

	Out
}

fn Help() {
	print!("{}", Commands::Help());
}

fn State(Path:&std::path::Path) -> Result<(), String> {
	println!(
		"capabilities {} compositions {} routes {} manifests {} machines {} \
		 commands {} services {} channels {} conditions {} proxies {} schemas \
		 {} changes {} plans {}",
		Store::Capability::Read(Path).map(|Each| Each.len()).unwrap_or(0),
		Store::Composition::Read(Path).map(|Each| Each.len()).unwrap_or(0),
		Store::Route::Read(Path).map(|Each| Each.len()).unwrap_or(0),
		Store::Manifest::Read(Path).map(|Each| Each.len()).unwrap_or(0),
		Store::Machine::Read(Path).map(|Each| Each.len()).unwrap_or(0),
		Store::Command::Read(Path).map(|Each| Each.len()).unwrap_or(0),
		Store::Service::Read(Path).map(|Each| Each.len()).unwrap_or(0),
		Store::Channel::Read(Path).map(|Each| Each.len()).unwrap_or(0),
		Store::Condition::Read(Path).map(|Each| Each.len()).unwrap_or(0),
		Store::Proxy::Read(Path).map(|Each| Each.len()).unwrap_or(0),
		Store::Schema::Read(Path).map(|Each| Each.len()).unwrap_or(0),
		Store::Change::Read(Path).map(|Each| Each.len()).unwrap_or(0),
		Store::Plan::Read(Path).map(|Each| Each.len()).unwrap_or(0),
	);

	Ok(())
}

fn List_Commands(
	Path:&std::path::Path,

	Filter:Option<&str>,
) -> Result<(), String> {
	let Rows = Store::Command::Read(Path)?;

	let Filtered:Vec<_> = Rows
		.iter()
		.filter(|Each| {
			Filter.map(|Needle| Each.Id.contains(Needle)).unwrap_or(true)
		})
		.collect();

	println!("{} command(s)", Filtered.len());

	for Each in Filtered.iter().take(24) {
		println!(
			"  {:<48} {:<8} {}:{}",
			Each.Id,
			Each.Side,
			Each.Module,
			Each.Line.unwrap_or(0)
		);
	}

	Ok(())
}

fn List_Services(
	Path:&std::path::Path,

	Filter:Option<&str>,
) -> Result<(), String> {
	let Rows = Store::Service::Read(Path)?;

	let Filtered:Vec<_> = Rows
		.iter()
		.filter(|Each| {
			Filter.map(|Needle| Each.Id.contains(Needle)).unwrap_or(true)
		})
		.collect();

	println!("{} service(s)", Filtered.len());

	for Each in Filtered.iter().take(24) {
		println!(
			"  {:<40} {:<10} {:<8} {}",
			Each.Id, Each.Symbol, Each.Side, Each.Module
		);
	}

	Ok(())
}

fn Machine(Path:&std::path::Path, Words:&[&str]) -> Result<(), String> {
	if Words.get(1) != Some(&"add") {
		println!("usage: machine add <machine> <from> <event> <to> <guard>");

		return Ok(());
	}

	if Words.len() < 7 {
		println!("usage: machine add <machine> <from> <event> <to> <guard>");

		return Ok(());
	}

	let mut Rows = Store::Machine::Read(Path)?;

	let One = Store::Machine::Type {
		Machine:Words[2].to_string(),

		From:Words[3].to_string(),

		Event:Words[4].to_string(),

		To:Words[5].to_string(),

		Guard:Words[6].to_string(),
	};

	Rows.retain(|Each| Each.Key() != One.Key());

	Rows.push(One.clone());

	let Count = Store::Machine::Write(Path, &Rows)?;

	println!(
		"machine added: {} --{}--> {} (guard {}) · {} transition(s)",
		One.Machine, One.Event, One.To, One.Guard, Count
	);

	Ok(())
}
