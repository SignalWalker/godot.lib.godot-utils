use godot::{
    classes::{Resource, class_macros::private::virtuals::Xrvrs::Gd, resource_loader::CacheMode},
    obj::{GodotClass, Inherits},
};

use crate::{
    resource_path::{LoadResourcePathError, ResourcePath},
    settings::{GetDefinedSettingError, SettingDefinition},
};

#[derive(thiserror::Error)]
pub enum LoadResourcePathSettingError<Setting, ResClass>
where
    Setting: SettingDefinition + ?Sized,
    ResClass: GodotClass + Inherits<Resource>,
{
    #[error(transparent)]
    Setting(#[from] GetDefinedSettingError<Setting>),
    #[error("{key} is present, but it is an empty string", key = Setting::KEY)]
    SettingIsEmpty,
    #[error(transparent)]
    Load(#[from] LoadResourcePathError<ResClass>),
}

impl<S, R> std::fmt::Debug for LoadResourcePathSettingError<S, R>
where
    S: SettingDefinition,
    R: GodotClass + Inherits<Resource>,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Setting(arg0) => f.debug_tuple("Setting").field(arg0).finish(),
            Self::SettingIsEmpty => f.debug_tuple("SettingIsEmpty").field(&S::KEY).finish(),
            Self::Load(arg0) => f.debug_tuple("Load").field(arg0).finish(),
        }
    }
}

pub trait ResourcePathSettingDefinition<ResClass>:
    SettingDefinition<Value = ResourcePath<ResClass>>
where
    ResClass: GodotClass + Inherits<Resource>,
{
    /// Try to get this setting and load the resource to which it paths.
    fn try_load(
        cache_mode: CacheMode,
    ) -> Result<Gd<ResClass>, LoadResourcePathSettingError<Self, ResClass>>;
}

impl<Def, ResClass> ResourcePathSettingDefinition<ResClass> for Def
where
    ResClass: GodotClass + Inherits<godot::prelude::Resource>,
    Def: SettingDefinition<Value = ResourcePath<ResClass>>,
{
    fn try_load(
        cache_mode: CacheMode,
    ) -> Result<Gd<ResClass>, LoadResourcePathSettingError<Self, ResClass>> {
        let path = Self::try_get()?;
        if path.is_empty() {
            return Err(LoadResourcePathSettingError::SettingIsEmpty);
        }
        path.load(cache_mode).map_err(From::from)
    }
}
