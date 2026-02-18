use std::error::Error;
slint::include_modules!();
impl Inv {
	fn _drop(&mut self, _i: i32) {}
}
fn main() -> Result<(), Box<dyn Error>> {
	let ui = App::new()?;
	ui.run()?;
	Ok(())
}
