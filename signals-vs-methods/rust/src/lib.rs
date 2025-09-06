mod rust_listener;
mod rust_emitter;

use godot::prelude::*;

struct SignalsVsMethodsExtension;

#[gdextension]
unsafe impl ExtensionLibrary for SignalsVsMethodsExtension {}
