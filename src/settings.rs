use godot::{
    classes::{
        ProjectSettings,
        class_macros::private::virtuals::ZipReader::{
            Dictionary, GString, GodotStringExt, Variant,
        },
    },
    meta::{FromGodot, GodotConvert, ToGodot},
    obj::Singleton,
};

mod resource_path;
pub use resource_path::*;

mod project_settings_ext;
pub use project_settings_ext::*;

mod setting_def_ext;
pub use setting_def_ext::*;

pub trait SettingDefinition {
    const KEY: &'static str;
    const ADVANCED: bool;
    const INTERNAL: bool;
    type Value: FromGodot;

    fn default_value() -> godot::prelude::Variant;

    // -------- provided --------

    /// Equivalent to `ProjectSettings::singleton().try_get_defined_setting()`
    fn try_get() -> Result<Self::Value, GetDefinedSettingError<Self>> {
        ProjectSettings::singleton().try_get_defined_setting::<Self>()
    }

    fn hint_dict() -> Dictionary<GString, Variant> {
        let shape = Self::Value::godot_shape();
        let hint_info = shape.export_hint();
        let mut res = Dictionary::new();
        res.set("name", &Self::KEY.to_variant());
        res.set("value", &Self::default_value());
        res.set("type", &shape.variant_type().to_variant());
        res.set("hint", &hint_info.hint.to_variant());
        res.set("hint_string", &hint_info.hint_string.to_variant());
        res
    }

    fn register() {
        let mut settings = ProjectSettings::singleton();
        let name = Self::KEY.to_gstring();
        let def_value = Self::default_value();

        if !settings.has_setting(&name) {
            settings.set_setting(&name, &def_value);
        }

        settings.set_initial_value(&name, &def_value);

        settings.add_property_info(&Self::hint_dict());

        settings.set_as_basic(&name, !Self::ADVANCED);
        settings.set_as_internal(&name, Self::INTERNAL);
    }
}
