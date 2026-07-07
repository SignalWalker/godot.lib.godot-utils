use std::marker::PhantomData;

use godot::{
    classes::class_macros::private::virtuals::ZipReader::{GString, GodotStringExt, StringName},
    meta::{FromGodot, GodotConvert, ToGodot, conv::ByRef, shape::GodotShape},
    obj::GodotClass,
    register::info::{PropertyHint, PropertyHintInfo, PropertyUsageFlags},
};

mod resource_loader_ext;
pub use resource_loader_ext::*;

mod path_extension;
pub use path_extension::*;

mod variant_ext;
pub use variant_ext::*;

pub struct ResourcePath<Resource> {
    pub path: GString,
    _res: PhantomData<Resource>,
}

impl<R> ResourcePath<R> {
    pub const fn new(path: GString) -> Self {
        Self {
            path,
            _res: PhantomData {},
        }
    }

    pub fn len(&self) -> usize {
        self.path.len()
    }

    pub fn is_empty(&self) -> bool {
        self.path.is_empty()
    }
}

impl<R> From<GString> for ResourcePath<R> {
    fn from(value: GString) -> Self {
        Self::new(value)
    }
}

impl<R> From<ResourcePath<R>> for GString {
    fn from(value: ResourcePath<R>) -> Self {
        value.path
    }
}

impl<R> From<&StringName> for ResourcePath<R> {
    fn from(value: &StringName) -> Self {
        Self::new(GString::from(value))
    }
}

impl<R> From<&str> for ResourcePath<R> {
    fn from(value: &str) -> Self {
        Self::new(GString::from(value))
    }
}

impl<R> From<&String> for ResourcePath<R> {
    fn from(value: &String) -> Self {
        Self::new(GString::from(value))
    }
}

impl<R> Clone for ResourcePath<R> {
    fn clone(&self) -> Self {
        Self {
            path: self.path.clone(),
            _res: PhantomData {},
        }
    }
}

impl<R> PartialEq for ResourcePath<R> {
    fn eq(&self, other: &Self) -> bool {
        self.path == other.path
    }
}

impl<R> Eq for ResourcePath<R> where GString: Eq {}

impl<R> std::hash::Hash for ResourcePath<R> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.path.hash(state);
    }
}

impl<R> std::fmt::Display for ResourcePath<R> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.path, f)
    }
}

impl<R: GodotClass> std::fmt::Debug for ResourcePath<R> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ResourcePath")
            .field("class", &R::class_id())
            .field("path", &self.path)
            .finish()
    }
}

impl<R> GodotConvert for ResourcePath<R>
where
    R: PathExtension,
{
    type Via = GString;

    fn godot_shape() -> godot::meta::shape::GodotShape {
        let hint_string = R::HINT_STRING.to_gstring();
        let var_hint = PropertyHintInfo {
            hint: PropertyHint::FILE,
            hint_string: hint_string.clone(),
        };
        let export_hint = PropertyHintInfo {
            hint: var_hint.hint,
            hint_string,
        };
        GodotShape::Custom {
            variant_type: Self::Via::godot_shape().variant_type(),
            var_hint,
            export_hint,
            class_name: None,
            usage_flags: PropertyUsageFlags::NONE,
            metadata: godot::register::info::ParamMetadata::NONE,
        }
    }
}

impl<R> ToGodot for ResourcePath<R>
where
    Self: GodotConvert<Via = GString>,
{
    type Pass = ByRef;

    fn to_godot(&self) -> godot::meta::ToArg<'_, Self::Via, Self::Pass> {
        &self.path
    }
}

impl<R> FromGodot for ResourcePath<R>
where
    Self: GodotConvert<Via = GString>,
{
    fn try_from_godot(via: Self::Via) -> Result<Self, godot::prelude::ConvertError> {
        Ok(Self::new(via))
    }

    fn from_godot(via: Self::Via) -> Self {
        Self::new(via)
    }
}
