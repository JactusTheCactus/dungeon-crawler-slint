use slint_build::compile;
fn main() {
	if let Err(e) = compile("ui/app.slint") {
		panic!("UI Compilation Failed: {e}")
	}
}
