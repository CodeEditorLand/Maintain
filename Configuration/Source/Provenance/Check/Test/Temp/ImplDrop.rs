//! # Provenance::Check::Test::Temp::ImplDrop: remove the temporary root on drop

impl Drop for super::Struct {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}
