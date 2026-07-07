use godot::{
    classes::PackedScene,
    obj::{GodotClass, Inherits},
};

pub trait PathExtension: GodotClass + Inherits<godot::classes::Resource> {
    const HINT_STRING: &'static str;
}

impl PathExtension for PackedScene {
    const HINT_STRING: &'static str = "*.tscn";
}
