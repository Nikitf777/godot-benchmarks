use godot::prelude::*;

#[derive(GodotClass)]
#[class(init, base=Node)]
pub struct RustListener {
	base: Base<Node>
}

#[godot_api]
impl RustListener {
	#[func]
	pub fn on_rust_emitter_emitted(&mut self, param1: f32, param2: i32) { }
	
	#[func]
	#[inline(never)]
	pub fn method(&self, param1: f32, param2: i32) { }
}
