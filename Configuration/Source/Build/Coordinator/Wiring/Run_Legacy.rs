//! # Build::Coordinator::Wiring::Run_Legacy: run the real legacy profile sequence through a fresh coordinator session

/// Run the real legacy profile sequence `Prepare -> Execute -> Size ->
/// Package` through a fresh coordinator session. The package stage is a no-op
/// unless `Request.Requested` is true.
///
/// Returns `None` when already inside a Tokio runtime or when the
/// current-thread runtime cannot be built, so the caller falls back to the
/// synchronous sequence. The original typed `Generator::Runtime::Error::Enum`
/// of a failing `Prepare`/`Execute` is preserved; coordinator-generated
/// refusals surface as `Enum::Refused`.
pub fn Fn(
	Root: &std::path::Path,

	Plan_Value: &crate::Build::Resolution::Plan::ResolutionPlanRow,

	Profile: &str,

	Config: &crate::Configuration::MaintainConfigurationRow,

	Environment: &BBTreeMap<String, String>,

	BuildArgs: &[String],

	Request: &crate::Build::Package::Stage::Request,
) -> Option<::Generator::Runtime::Error::Result::ErrorResultType<()>> {
	if Hosted::Execution::Runtime::Available() {
		return None;
	}

	let Runtime = match Hosted::Execution::Runtime::Current_Thread() {
		Ok(Runtime) => Runtime,

		Err(_) => return None,
	};

	// The legacy stage order is derived by the one build-ordering owner
	// (`Build::Order::Stages(Pipeline::Legacy)`) from declared stage
	// inputs/outputs; this adapter maps each ordered stage id once through
	// `Stage_Kind::From_Legacy_Stage` and never keeps a second stage list.
	let Stages = match crate::Build::Order::Stages(
		crate::Build::Order::Pipeline::Legacy,
		None,
	) {
		Ok(Stages) => Stages,

		Err(Why) => {
			return Some(Err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
					format!("build order: {Why}"),
				),
			));
		},
	};

	let Coordinated_Plan = Plan::New(
		Stages
			.iter()
			.map(|Each| {
				let Kind = Stage_Kind::From_Legacy_Stage(&Each.ID)
					.unwrap_or_else(|| Stage_Kind::Named(Each.ID.clone()));

				Stage_Spec::New(Kind, Each.ID.clone())
			})
			.collect(),
	);

	let Profile = Profile.to_string();

	let Config = Config.clone();

	let Environment = Environment.clone();

	let BuildArgs = BuildArgs.to_vec();

	let Root = Root.to_path_buf();

	let Plan_Value = Plan_Value.clone();

	let Request = Request.clone();

	let Slot: Arc<
		Mutex<Option<::Generator::Runtime::Error::RuntimeErrorEnum>>,
	> = Arc::new(Mutex::new(None));

	let Slot_For_Runner = Arc::clone(&Slot);

	let Runner: Runner = Arc::new(move |Invocation: &Invocation| {
		match &Invocation.Stage.Kind {
			Stage_Kind::Prepare => {
				match crate::Build::Driver::CLI::Stage::Prepare::Fn(
					&Environment,
				) {
					Ok(()) => Ok(String::from("Rest/Tree ready")),

					Err(Cause) => {
						let Text = Cause.to_string();

						*Slot_For_Runner
							.lock()
							.unwrap_or_else(|Each| Each.into_inner()) =
							Some(Cause);

						Err(Text)
					},
				}
			},

			Stage_Kind::Execute => {
				match crate::Build::Driver::CLI::Stage::Execute::Fn(
					&Profile,
					&Config,
					&Environment,
					&BuildArgs,
				) {
					Ok(()) => Ok(String::from("build command finished")),

					Err(Cause) => {
						let Text = Cause.to_string();

						*Slot_For_Runner
							.lock()
							.unwrap_or_else(|Each| Each.into_inner()) =
							Some(Cause);

						Err(Text)
					},
				}
			},

			Stage_Kind::Size => {
				crate::Build::Driver::CLI::Size::Size::Fn(
					&Profile,
					&Environment,
				);

				Ok(String::from("sizes reported"))
			},

			Stage_Kind::Package => {
				if !Request.Requested {
					Ok(String::from("package not requested"))
				} else {
					match crate::Build::Package::Stage::Stage_Package(
						&Root,
						&Plan_Value,
						&Environment,
						&Request,
					) {
						Ok(Outcome) => {
							Ok(format!(
								"portable package verified: {}",
								Outcome.Manifest_SHA256
							))
						},

						Err(Cause) => Err(Cause),
					}
				}
			},

			Other => {
				Err(format!(
					"build coordinator legacy plan received unexpected stage `{}`",
					Other.As_Str()
				))
			},
		}
	});

	let Outcome =
		Hosted::Execution::Runtime::Block_On_Owned(&Runtime, async move {
			let Handle = Start(Options::default(), Runner, |_| {});

			Handle.Run(&Coordinated_Plan).await
		});

	match Outcome {
		Ok(_) => Some(Ok(())),

		Err(Why) => {
			let Stored =
				Slot.lock().unwrap_or_else(|Each| Each.into_inner()).take();

			Some(Err(Stored.unwrap_or_else(|| {
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
					Why.Message,
				)
			})))
		},
	}
}

use std::sync::{Arc, Mutex};

use bbtree::unsync::BBTreeMap;

use crate::Build::Coordinator::{
    Entry::Start::Fn as Start,
    Plan::{
        Invocation::Struct as Invocation,
        Runner::Type as Runner,
        Stage_Spec::Struct as Stage_Spec,
        Struct as Plan,
    },
    View::Options::Struct as Options,
    Vocabulary::Stage_Kind::Enum as Stage_Kind,
};
