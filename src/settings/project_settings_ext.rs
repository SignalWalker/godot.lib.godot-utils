use std::{fmt::Debug, marker::PhantomData};

use godot::{
    classes::class_macros::private::virtuals::ZipReader::GodotStringExt, meta::error::ConvertError,
};

use crate::settings::SettingDefinition;

#[derive(thiserror::Error)]
pub enum GetDefinedSettingError<Definition: SettingDefinition + ?Sized> {
    #[error(transparent)]
    Convert(#[from] ConvertError),
    #[error("setting definition has not been registered: {key}", key = Definition::KEY)]
    Unregistered(std::marker::PhantomData<Definition>),
}

impl<Def> Debug for GetDefinedSettingError<Def>
where
    Def: SettingDefinition,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Convert(arg0) => f.debug_tuple("Convert").field(arg0).finish(),
            Self::Unregistered(_) => f.debug_tuple("Unregistered").field(&Def::KEY).finish(),
        }
    }
}

pub trait ProjectSettingsExt {
    fn try_get_defined_setting<Definition>(
        &self,
    ) -> Result<Definition::Value, GetDefinedSettingError<Definition>>
    where
        Definition: SettingDefinition + ?Sized;
}

impl ProjectSettingsExt for godot::classes::ProjectSettings {
    fn try_get_defined_setting<Definition>(
        &self,
    ) -> Result<Definition::Value, GetDefinedSettingError<Definition>>
    where
        Definition: SettingDefinition + ?Sized,
    {
        let name = Definition::KEY.to_gstring();
        if !self.has_setting(&name) {
            return Err(GetDefinedSettingError::Unregistered(PhantomData {}));
        }
        self.get_setting(&name)
            .try_to::<Definition::Value>()
            .map_err(From::from)
    }
}
