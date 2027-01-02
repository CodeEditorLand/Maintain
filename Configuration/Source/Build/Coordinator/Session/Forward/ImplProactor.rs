//! # Build::Coordinator::Session::Forward::ImplProactor: Proactor trait implementation

impl ProactorTrait for super::Struct {
	type Completion = Completion<String, String>;

	type Event = Completion<String, String>;

	fn completed(
		&mut self,

		Completion: Self::Completion,

		out: &mut Outbox<Self::Event>,
	) {
		out.push(Completion);
	}
}

use ::Reactor::{
    Actor::{Outbox, Proactor as ProactorTrait},
    Completion,
};
