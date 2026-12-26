//! # Repository::Upkeep::Settings::Setting::Model::Call: one `gh api` call

/// One `gh api` call: method, path suffix, and the fields it sends.
pub struct Struct {

	/// The HTTP method of the call.
	pub Method:&'static str,

	/// The API path suffix under `repos/<owner>/<repository>/`, or empty for
	/// the starred-repository call.
	pub Path:&'static str,

	/// The `-f key=value` pairs the call sends.
	pub Field:&'static [(&'static str, &'static str)],
}
