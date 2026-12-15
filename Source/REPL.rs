//! # REPL: the live REPL over the Knowledge store
//!
//! ## What this is
//!
//! A line-oriented REPL over `Target/Knowledge.redb`: query the facts and model the
//! build derives (capabilities, compositions, routes, manifests, commands, services,
//! channels, conditions, proxies, schemas, machines, plans, changes), inspect and
//! insert state-machine transitions, and advance a machine. It is the development
//! surface for the rail/reducer/subscription model while the build runs.
//!
//! ## Why it exists
//!
//! The store is the live state of the build; a REPL lets a developer (human or agent)
//! ask "what is the current capability of the system?" and change the machine table
//! without editing source. Rest provisions the facts (OXC); the REPL reads them.
//!
//! ## What it refuses
//!
//! - An unknown command: named, with a hint to `help`.
//! - A malformed `machine add`: refused with the expected shape.

use std::io::{BufRead, Write};
use std::path::PathBuf;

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

	println!("Land REPL - store {}", Path.display());

	println!("type `help` for commands; `quit` to leave");

	let Stdin = std::io::stdin();

	let mut Input = Stdin.lock();

	let mut Line = String::new();

	let mut Code_Mode = false;

	loop {
		print!("{}", if Code_Mode { "code> " } else { "land> " });

		let _ = std::io::stdout().flush();

		Line.clear();

		let Read = Input.read_line(&mut Line).map_err(|Each| format!("{Each}"))?;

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

			if let Err(Why) = crate::Code::Eval(&Path, &Trimmed) {
				println!("code: {Why}");
			}

			continue;
		}

		if let Some(Rest) = Trimmed.strip_prefix(':') {
			if let Err(Why) = crate::Code::Eval(&Path, Rest) {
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

				println!("code mode - `type <Name>`, `member <Type>.<Name>`, `hole <prefix>`, `schema <prefix>`, `meaning <ts>`, `feature <Name>`, `when <flag>`, `land <rust>`, `help`; `exit` leaves");
			},

			_ => {},
		}

		if Words[0] == "code" {
			continue;
		}

		let Started = std::time::Instant::now();

		let Outcome = Dispatch(&Path, &Words);

		crate::Telemetry::Record(&Words[0], &Words[1..], Started.elapsed(), Outcome.is_ok());

		Outcome?;
	}

	Ok(())
}

fn Dispatch(Path:&std::path::Path, Words:&[&str]) -> Result<(), String> {
	match Words[0] {
		"quit" | "exit" => return Ok(()),

		"help" => Help(),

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
					"{} provided_by={} compiled={} feature={} rail={} flag={} subscribed={} tokens={}",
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

				let Some(One) = Rows.iter().find(|Each| Each.Command == Words[1]) else {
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
					One.Command, One.Handler, One.Owner, One.Capability, One.State, Rail
				);
			},

			"routes" => {
				for Each in Store::Route::Read(&Path)? {
					println!(
						"{:<44} {:<18} {:<10} {:<14} {}",
						Each.Command, Each.Handler, Each.Owner, Each.Capability, Each.State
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

				let Found:Vec<_> = Rows.iter().filter(|Each| Each.Id == Words[1]).collect();

				if Found.is_empty() {
					println!("service `{}` is absent", Words[1]);
				}

				for Each in Found {
					println!("{} symbol={} side={} dependents={} at {}:{}", Each.Id, Each.Symbol, Each.Side, Each.Dependents, Each.Module, Each.Line.unwrap_or(0));
				}
			},

			"services" => List_Services(&Path, Words.get(1).copied())?,

			"channel" => {
				if Words.len() < 2 {
					println!("usage: channel <id>");

					return Ok(());
				}

				let Rows = Store::Channel::Read(&Path)?;

				let Found:Vec<_> = Rows.iter().filter(|Each| Each.Id == Words[1]).collect();

				if Found.is_empty() {
					println!("channel `{}` is absent", Words[1]);
				}

				for Each in Found {
					println!("{} service={} side={} at {}:{}", Each.Id, Each.Service, Each.Side, Each.Module, Each.Line.unwrap_or(0));
				}
			},

			"channels" => {
				for Each in Store::Channel::Read(&Path)? {
					println!("{:<32} {:<24} {:<8} {}", Each.Id, Each.Service, Each.Side, Each.Module);
				}
			},

			"conditions" => {
				let Rows = Store::Condition::Read(&Path)?;

				println!("{} condition(s)", Rows.len());

				for Each in Rows.iter().take(12) {
					println!("  {:<18} {}:{}", Each.Kind, Each.Module, Each.Line.unwrap_or(0));
				}
			},

			"proxy" => {
				if Words.len() < 2 {
					println!("usage: proxy <id>");

					return Ok(());
				}

				let Rows = Store::Proxy::Read(&Path)?;

				let Found:Vec<_> = Rows.iter().filter(|Each| Each.Id == Words[1]).collect();

				if Found.is_empty() {
					println!("proxy `{}` is absent", Words[1]);
				}

				for Each in Found {
					println!("{} interface={} side={} at {}:{}", Each.Id, Each.Interface, Each.Side, Each.Module, Each.Line.unwrap_or(0));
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

				let (Rails, Touches) = Store::Rail::Reduce(&Capabilities, &Compositions, &Routes, &Active.Composition, &Existing)?;

				Store::Rail::Write(&Path, &Rails)?;

				Store::Rail::Write_Touches(&Path, &Touches)?;

				let Digest = Store::Model::Digest_Of(
					&Rails.iter().map(|Each| format!("{}={}", Each.Id, Each.State)).collect::<Vec<_>>().join(";"),
				);

				let Touch_Keys:Vec<String> = Touches.iter().map(|Each| format!("{}#{}", Each.Rail, Each.Seq)).collect();

				let _ = Store::Reduction::Append(&Path, "Rail::Reduce", &Digest, &Touch_Keys);

				println!("{} rail(s), {} touch(es) for {}", Rails.len(), Touches.len(), Active.Composition);

				for Each in Rails.iter().filter(|Each| Each.State == "On").take(16) {
					println!("  {} = {} #{}", Each.Id, Each.State, Each.Seq);
				}
			},

			"subscriptions" => {
				for Each in Store::Subscription::Read(&Path)? {
					println!("{:<24} {:<32} {:<12} {}", Each.Id, Each.Rail, Each.Consumer, Each.Detail);
				}
			},

			"touches" => {
				let Rows = Store::Rail::Read_Touches(&Path)?;

				println!("{} touch(es)", Rows.len());

				for Each in Rows.iter().rev().take(16) {
					println!("  {:<44} {} {} #{}", Each.Rail, Each.Event, Each.State, Each.Seq);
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

				let (Rails, Touches) = Store::Rail::Reduce(&Capabilities, &Compositions, &Routes, Words[1], &Existing)?;

				Store::Rail::Write(&Path, &Rails)?;

				Store::Rail::Write_Touches(&Path, &Touches)?;

				let Digest = Store::Model::Digest_Of(
					&Rails.iter().map(|Each| format!("{}={}", Each.Id, Each.State)).collect::<Vec<_>>().join(";"),
				);

				let Touch_Keys:Vec<String> = Touches.iter().map(|Each| format!("{}#{}", Each.Rail, Each.Seq)).collect();

				let _ = Store::Reduction::Append(&Path, "Rail::Reduce", &Digest, &Touch_Keys);

				println!("selected {} · {} rail(s), {} touch(es)", Words[1], Rails.len(), Touches.len());
			},

			"emulate" => {
				let Rails = Store::Rail::Read(&Path).unwrap_or_default();

				let Subscriptions = Store::Subscription::Read(&Path).unwrap_or_default();

				println!("cfg flags:");

				print!("{}", Store::Emit::Cfg_Flags_From(&Rails, &Subscriptions));

				for Each in Rails.iter().filter(|Each| Each.Id.starts_with("Route/")) {
					println!("route {:<44} {}", Each.Id.trim_start_matches("Route/"), Each.State);
				}
			},

			"check" => {
				let Diagnostics = Store::Check::Run(&Path)?;

				if Diagnostics.is_empty() {
					println!("ok: checks passed");
				} else {
					for Each in &Diagnostics {
						println!("{}[{}]: {} at {}", Each.Severity.to_lowercase(), Each.Check, Each.Message, Each.Subject);
					}

					println!("{} diagnostic(s)", Diagnostics.len());
				}
			},

			"diagnostics" => {
				let Rows = Store::Check::Read_Diagnostics(&Path)?;

				println!("{} diagnostic(s)", Rows.len());

				for Each in &Rows {
					println!("{}[{}]: {} at {}", Each.Severity.to_lowercase(), Each.Check, Each.Message, Each.Subject);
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
					println!("reducer `{}` has no reduction yet (reducers)", Words[1]);
				}

				for Each in Rows.iter().rev().take(8) {
					let Short:String = Each.Output_Digest.chars().take(12).collect();

					println!("{} #{} digest={} touches={} [{}]", Each.Reducer, Each.Seq, Short, Each.Touches.len(), Each.Touches.iter().take(4).cloned().collect::<Vec<_>>().join(", "));
				}
			},

			"reductions" => {
				let Rows = Store::Reduction::Read(&Path)?;

				println!("{} reduction(s)", Rows.len());

				for Each in Rows.iter().rev().take(12) {
					println!("  {:<20} #{} {} touch(es) {}", Each.Reducer, Each.Seq, Each.Touches.len(), Each.Output_Digest.chars().take(12).collect::<String>());
				}
			},

			"reducers" => {
				let Rows = Store::Reducer::Read(&Path).unwrap_or_default();

				for Each in Rows {
					println!("{:<30} {:<10} {:<8} reads {:<64} writes {}", Each.Id, Each.Element, Each.Kind, Each.Reads.join(","), Each.Writes.join(","));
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
					"{} element={} capability={} reducer={} macro={} checks={} rails=[{}]",
					One.Id,
					One.Element,
					One.Capability,
					One.Reducer,
					One.Macro,
					One.Checks.join(","),
					States.join(", ")
				);
			},

			"features" => {
				let Rows = Store::Feature::Read(&Path).unwrap_or_default();

				for Each in Rows {
					println!("{:<16} {:<10} capability={} reducer={} macro={} checks={} rails={}", Each.Id, Each.Element, Each.Capability, Each.Reducer, Each.Macro, Each.Checks.join(","), Each.Rails.join(","));
				}
			},

			"reduce" => {
				if Words.len() < 2 {
					println!("usage: reduce <reducer> (reducers)");

					return Ok(());
				}

				match Words[1] {
					"Rail::Reduce" => {
						let Active = Store::Selection::Active(&Path)?;

						let Capabilities = Store::Capability::Read(&Path)?;

						let Compositions = Store::Composition::Read(&Path)?;

						let Routes = Store::Route::Read(&Path)?;

						let Existing = Store::Rail::Read(&Path).unwrap_or_default();

						let (Rails, Touches) = Store::Rail::Reduce(&Capabilities, &Compositions, &Routes, &Active.Composition, &Existing)?;

						Store::Rail::Write(&Path, &Rails)?;

						Store::Rail::Write_Touches(&Path, &Touches)?;

						let Digest = Store::Model::Digest_Of(
							&Rails.iter().map(|Each| format!("{}={}", Each.Id, Each.State)).collect::<Vec<_>>().join(";"),
						);

						let Touch_Keys:Vec<String> = Touches.iter().map(|Each| format!("{}#{}", Each.Rail, Each.Seq)).collect();

						let Seq = Store::Reduction::Append(&Path, "Rail::Reduce", &Digest, &Touch_Keys)?;

						println!("reduce Rail::Reduce → {} rail(s), {} touch(es), reduction {:?}", Rails.len(), Touches.len(), Seq);
					},

					"Manifest::Derive_From_Rails" => {
						let Capabilities = Store::Capability::Read(&Path)?;

						let Compositions = Store::Composition::Read(&Path)?;

						let Routes = Store::Route::Read(&Path)?;

						let Manifests:Vec<Store::Manifest::Type> = Compositions
							.iter()
							.map(|One| {
								let (Rails, _) = Store::Rail::Reduce(&Capabilities, &Compositions, &Routes, &One.Id, &[]).expect("reduces rails");

								Store::Manifest::Derive_From_Rails(One, &Rails, &Capabilities, &Routes)
							})
							.collect();

						Store::Manifest::Write(&Path, &Manifests)?;

						let Digest = Store::Model::Digest_Of(
							&Manifests.iter().map(|Each| format!("{}|{}|{}", Each.Composition, Each.Included.join(","), Each.Forbidden.join(","))).collect::<Vec<_>>().join(";"),
						);

						let Seq = Store::Reduction::Append(&Path, "Manifest::Derive_From_Rails", &Digest, &[])?;

						println!("reduce Manifest::Derive_From_Rails → {} manifest(s), reduction {:?}", Manifests.len(), Seq);
					},

					"Check::Run" => {
						let Diagnostics = Store::Check::Run(&Path)?;

						let Digest = Store::Model::Digest_Of(
							&Diagnostics.iter().map(|Each| format!("{}@{}", Each.Check, Each.Subject)).collect::<Vec<_>>().join(";"),
						);

						let Seq = Store::Reduction::Append(&Path, "Check::Run", &Digest, &[])?;

						println!("reduce Check::Run → {} diagnostic(s), reduction {:?}", Diagnostics.len(), Seq);

						for Each in &Diagnostics {
							println!("{}[{}]: {} at {}", Each.Severity.to_lowercase(), Each.Check, Each.Message, Each.Subject);
						}
					},

					Other => println!("refused: unknown reducer `{Other}` (try `reducers`)"),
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

				let Some(Composition) = Compositions.iter().find(|Each| Each.Id == Words[1]) else {
					println!("composition `{}` is absent", Words[1]);

					return Ok(());
				};

				let (Rails, _) = Store::Rail::Reduce(&Capabilities, &Compositions, &Routes, &Composition.Id, &[])?;

				let Manifest = Store::Manifest::Derive_From_Rails(Composition, &Rails, &Capabilities, &Routes);

				println!("manifest {} · included {} forbidden {}", Manifest.Composition, Manifest.Included.len(), Manifest.Forbidden.len());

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

				let (Expected, _) = Store::Rail::Reduce(&Capabilities, &Compositions, &Routes, &Active.Composition, &Rails)?;

				let mut Drift = 0;

				for One in &Expected {
					match Rails.iter().find(|Each| Each.Id == One.Id) {
						Some(Found) if Found.State == One.State => {},

						Some(Found) => {
							println!("~ {} {} -> {}", One.Id, Found.State, One.State);

							Drift += 1;
						},

						None => {
							println!("+ {} {}", One.Id, One.State);

							Drift += 1;
						},
					}
				}

				let Manifests = Store::Manifest::Read(&Path).unwrap_or_default();

				if let Some(Composition) = Compositions.iter().find(|Each| Each.Id == Active.Composition) {
					let (Fresh, _) = Store::Rail::Reduce(&Capabilities, &Compositions, &Routes, &Composition.Id, &[])?;

					let Expected_Manifest = Store::Manifest::Derive_From_Rails(Composition, &Fresh, &Capabilities, &Routes);

					match Manifests.iter().find(|Each| Each.Composition == Composition.Id) {
						Some(Found) if *Found == Expected_Manifest => {},

						_ => {
							println!("~ manifest {} stale", Composition.Id);

							Drift += 1;
						},
					}
				}

				println!("diff {}: {} drift(s)", Active.Composition, Drift);
			},

			"requirements" => {
				let Rows = Store::Requirement::Read(&Path)?;

				println!("{} requirement(s)", Rows.len());

				for Each in &Rows {
					println!("{:<32} {:<8} {:<24} {:<48} {}", Each.Id, Each.Status, Each.Predicate, Each.Subject, Each.Gate);
				}
			},

			"receipts" => {
				let Rows = Store::Receipt::Read(&Path)?;

				println!("{} receipt(s)", Rows.len());

				for Each in Rows.iter().rev().take(16) {
					let Short:String = Each.Output.chars().take(12).collect();

					println!("{:<10} {:<32} {:<22} {:<12} {:<10} {}", Each.Element, Each.Id, Each.Rule, Short, Each.Verdict, Each.Gate);
				}
			},

			"selection" => {
				let Rows = Store::Selection::Read(&Path).unwrap_or_default();

				for Each in Rows {
					println!("{} composition={} destination={}", Each.Id, Each.Composition, Each.Destination);
				}
			},

			"machines" => {
				for Each in Store::Machine::Read(&Path)? {
					println!("{}: {} --{}--> {} (guard {})", Each.Machine, Each.From, Each.Event, Each.To, Each.Guard);
				}
			},

			"advance" => {
				if Words.len() < 5 {
					println!("usage: advance <machine> <from> <event>");

					return Ok(());
				}

				let Rows = Store::Machine::Read(&Path)?;

				match Store::Machine::Advance(&Rows, Words[1], Words[2], Words[3]) {
					Ok(To) => println!("{}:{} --{}--> {To}", Words[1], Words[2], Words[3]),

					Err(Why) => println!("refused: {Why}"),
				}
			},

			"machine" => Machine(&Path, &Words)?,

			"plans" => {
				for Each in Store::Plan::Read(&Path)? {
					println!("{:<16} {:<24} {} {}", Each.Id, Each.Schema, Each.Digest, Each.Revision);
				}
			},

			"changes" => {
				let Rows = Store::Change::Read(&Path)?;

				println!("{} change(s)", Rows.len());

				for Each in Rows.iter().take(12) {
					println!("  {:<48} {} {}", Each.Path, Each.Predicate, Each.Verdict);
				}
			},

			"watch" => Watch(&Path, &Words)?,

			"telemetry" => {
				match Words.get(1).copied() {
					Some("on") => {
						crate::Telemetry::Set(true);

						println!("telemetry on · {}", crate::Telemetry::Endpoint());
					},

					Some("off") => {
						crate::Telemetry::Set(false);

						println!("telemetry off");
					},

					Some("status") | None => {
						let State = match crate::Telemetry::Enabled() {
							true => "on",

							false => "off",
						};

						println!("telemetry {} · {}", State, crate::Telemetry::Endpoint());
					},

					Some(Other) => println!("usage: telemetry on|off|status (got `{Other}`)"),
				}
			},

			Other => println!("unknown command `{Other}`; type `help`"),
	}
	Ok(())
}

/// Cursor over the store for `watch`: keys already seen, per reducer seq.
struct Watch_State {
	Changes:std::collections::HashSet<String>,

	Touch_Seq:u64,

	Reductions:std::collections::HashMap<String, u64>,

	Primed:bool,
}

static WATCH:std::sync::OnceLock<std::sync::Mutex<Watch_State>> =
	std::sync::OnceLock::new();

fn Watch_Store() -> &'static std::sync::Mutex<Watch_State> {
	WATCH.get_or_init(|| {
		std::sync::Mutex::new(Watch_State {
			Changes:std::collections::HashSet::new(),

			Touch_Seq:0,

			Reductions:std::collections::HashMap::new(),

			Primed:false,
		})
	})
}

/// Poll the store once and print rows newer than the cursor.
fn Watch_Once(
	Path:&std::path::Path,

	Kind:Option<&str>,

	State:&mut Watch_State,
) -> Result<usize, String> {
	let mut Count = 0usize;

	if Kind.is_none() || Kind == Some("changes") {
		for Each in Store::Change::Read(Path)? {
			let Key = format!("{}@{}", Each.Path, Each.After);

			if State.Changes.insert(Key) && State.Primed {
				println!(
					"  change  {:<48} {} {}",
					Each.Path, Each.Predicate, Each.Verdict
				);

				Count += 1;
			}
		}
	}

	if Kind.is_none() || Kind == Some("touches") {
		let Rows = Store::Rail::Read_Touches(Path)?;

		let Highest = Rows.iter().map(|Each| Each.Seq).max().unwrap_or(0);

		if State.Primed {
			for Each in Rows.iter().filter(|Each| Each.Seq > State.Touch_Seq) {
				println!(
					"  touch   {:<44} {} {} #{}",
					Each.Rail, Each.Event, Each.State, Each.Seq
				);

				Count += 1;
			}
		}

		if Highest > State.Touch_Seq {
			State.Touch_Seq = Highest;
		}
	}

	if Kind.is_none() || Kind == Some("reductions") {
		for Each in Store::Reduction::Read(Path)? {
			let Last = State.Reductions.get(&Each.Reducer).copied().unwrap_or(0);

			if Each.Seq > Last {
				if State.Primed {
					let Short:String = Each.Output_Digest.chars().take(12).collect();

					println!(
						"  reduce  {:<20} #{} {} touch(es) {}",
						Each.Reducer,
						Each.Seq,
						Each.Touches.len(),
						Short
					);

					Count += 1;
				}

				State.Reductions.insert(Each.Reducer.clone(), Each.Seq);
			}
		}
	}

	Ok(Count)
}

/// `watch [changes|touches|reductions|all] [seconds]`: one-shot delta by
/// default, or poll for the given number of seconds printing new rows live.
fn Watch(Path:&std::path::Path, Words:&[&str]) -> Result<(), String> {
	let mut Kind:Option<&str> = None;

	let mut Seconds:u64 = 0;

	for Each in Words.iter().skip(1) {
		match *Each {
			"changes" | "touches" | "reductions" => Kind = Some(*Each),

			"all" => Kind = None,

			Other => {
				match Other.parse::<u64>() {
					Ok(Value) => Seconds = Value,

					Err(_) => {
						println!(
							"usage: watch [changes|touches|reductions|all] [seconds]"
						);

						return Ok(());
					},
				}
			},
		}
	}

	let Store = Watch_Store();

	let mut State = Store.lock().unwrap_or_else(|Each| Each.into_inner());

	let First = !State.Primed;

	if First {
		Watch_Once(Path, Kind, &mut State)?;

		State.Primed = true;
	}

	match Seconds {
		0 => {
			let Count = Watch_Once(Path, Kind, &mut State)?;

			println!(
				"watch: {} new event(s) · changes {} · touch seq {}",
				Count,
				State.Changes.len(),
				State.Touch_Seq
			);
		},

		_ => {
			let Started = std::time::Instant::now();

			let mut Total = 0usize;

			loop {
				Total += Watch_Once(Path, Kind, &mut State)?;

				if Started.elapsed().as_secs() >= Seconds {
					break;
				}

				std::thread::sleep(std::time::Duration::from_millis(500));
			}

			println!("watch: {} new event(s) in {}s", Total, Seconds);
		},
	}

	Ok(())
}

fn Help() {
	println!("commands:");
	println!("  state                 counts: facts, model, machines, manifests");
	println!("  capabilities [filter] Store::Capability rows (compiled/feature/tokens)");
	println!("  capability <id>       one capability with its rail state, flag and subscription");
	println!("  compositions          Store::Composition rows");
	println!("  routes                Store::Route rows");
	println!("  route <command>       one route with its rail state");
	println!("  manifests             Store::Manifest rows");
	println!("  commands [filter]     derived VSCode commands (optional substring)");
	println!("  services [filter]     derived VSCode services");
	println!("  service <id>          one service (symbol, side, dependents, module:line)");
	println!("  channels | conditions | proxies | schemas");
	println!("  channel <id>          one channel (service, side, module:line)");
	println!("  proxy <id>            one proxy (interface, side, module:line)");
	println!("  machines              Store::Machine transitions");
	println!("  advance <m> <from> <event>   pure machine advance");
	println!("  machine add <m> <from> <event> <to> <guard>   insert a transition");
	println!("  rails                 reduce rails for the active selection (writes rails + touches)");
	println!("  subscriptions         Store::Subscription rows");
	println!("  touches               rail touch journal");
	println!("  select <composition>  switch the active composition, reduce rails");
	println!("  emulate               show cfg flags + route rails the build would use");
	println!("  reducers              Store::Reducer rows (id, element, kind, reads, writes)");
	println!("  features              Store::Feature rows (capability, reducer, macro, checks, rails)");
	println!("  feature <id>          one feature with its rails resolved to states");
	println!("  reduce <reducer>      run Rail::Reduce | Manifest::Derive_From_Rails | Check::Run");
	println!("  manifest <composition> expected manifest from rails (included/forbidden)");
	println!("  code                  typed code mode (or `: <form>` one-shot; see code help)");
	println!("  selection             Store::Selection rows (active composition, destination)");
	println!("  diff                  rails + manifest drift against the reducer (emulator diff)");
	println!("  check                 run the checks (compiler-style diagnostics)");
	println!("  diagnostics           last diagnostics");
	println!("  reductions            reducer event journal");
	println!("  reduction <reducer>   reductions for one reducer (seq, digest, touches)");
	println!("  requirements          Store::Requirement rows (id, status, predicate, subject, gate)");
	println!("  receipts              Store::Receipt rows (element, id, rule, output, verdict, gate)");
	println!("  watch [changes|touches|reductions|all] [seconds]  new store rows since the last watch");
	println!("  telemetry on|off|status  OTLP traces + logs for this REPL session");
	println!("  plans | changes");
	println!("  quit | exit");
}

fn State(Path:&std::path::Path) -> Result<(), String> {
	println!(
		"capabilities {} compositions {} routes {} manifests {} machines {} commands {} services {} channels {} conditions {} proxies {} schemas {} changes {} plans {}",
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

fn List_Commands(Path:&std::path::Path, Filter:Option<&str>) -> Result<(), String> {
	let Rows = Store::Command::Read(Path)?;

	let Filtered:Vec<_> = Rows
		.iter()
		.filter(|Each| Filter.map(|Needle| Each.Id.contains(Needle)).unwrap_or(true))
		.collect();

	println!("{} command(s)", Filtered.len());

	for Each in Filtered.iter().take(24) {
		println!("  {:<48} {:<8} {}:{}", Each.Id, Each.Side, Each.Module, Each.Line.unwrap_or(0));
	}

	Ok(())
}

fn List_Services(Path:&std::path::Path, Filter:Option<&str>) -> Result<(), String> {
	let Rows = Store::Service::Read(Path)?;

	let Filtered:Vec<_> = Rows
		.iter()
		.filter(|Each| Filter.map(|Needle| Each.Id.contains(Needle)).unwrap_or(true))
		.collect();

	println!("{} service(s)", Filtered.len());

	for Each in Filtered.iter().take(24) {
		println!("  {:<40} {:<10} {:<8} {}", Each.Id, Each.Symbol, Each.Side, Each.Module);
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
