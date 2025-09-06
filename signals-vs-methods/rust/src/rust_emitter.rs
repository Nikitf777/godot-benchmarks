use crate::rust_listener::RustListener;
use godot::classes::Time;
use godot::prelude::*;

#[derive(GodotClass)]
#[class(init, base=Node)]
pub struct RustEmitter {
	#[export]
	listener: Option<Gd<RustListener>>,
	#[export]
	iterations: u32,

	base: Base<Node>,
}

#[godot_api]
impl RustEmitter {
	#[signal]
	pub fn emitted(param1: f32, param2: i32);
}

#[godot_api]
impl INode for RustEmitter {
	fn ready(&mut self) {
		let listener = self.listener.clone().unwrap();
		self.signals()
			.emitted()
			.connect_other(&listener, RustListener::on_rust_emitter_emitted);

		let mut start = Time::singleton().get_ticks_usec();
		for _ in 0..self.iterations {
			self.signals().emitted().emit(99.99, -8);
		}
		let mut finish = Time::singleton().get_ticks_usec();
		let mut elapsed_time = (finish - start) as f32;

		let signal_time = elapsed_time / 1000000.0;
		let signal_avg_time = elapsed_time / self.iterations as f32;

		start = Time::singleton().get_ticks_usec();
		for _ in 0..self.iterations {
			listener.bind().method(99.99, -8);
		}
		finish = Time::singleton().get_ticks_usec();
		elapsed_time = (finish - start) as f32;

		let method_time = elapsed_time / 1000000.0;
		let method_avg_time = elapsed_time / self.iterations as f32;
		
		godot_print!("Rust\t{}\t{}\t{}\t{}", signal_time, method_time, signal_avg_time, method_avg_time);
	}
}
