use godot::{
    classes::{
        class_macros::{
            private::virtuals::{
                Xrvrs::Gd,
                ZipReader::{GString, StringName, Variant},
            },
            sys::VariantType,
        },
        resource_loader::CacheMode,
    },
    prelude::{Inherits, Resource},
};

use crate::{LoadResourcePathError, ResourcePath};

#[derive(thiserror::Error)]
pub enum MaybeLoadResourceError<R>
where
    R: Inherits<Resource>,
{
    #[error("tried to load resource from null variant")]
    Null,
    #[error("expected {} or path from which to load resource; found {}", R::class_id(), .0)]
    UnexpectedType(Variant),
    #[error(transparent)]
    Load(#[from] LoadResourcePathError<R>),
}

impl<R> std::fmt::Debug for MaybeLoadResourceError<R>
where
    R: Inherits<Resource>,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Null => write!(f, "Null"),
            Self::UnexpectedType(arg0) => f.debug_tuple("UnexpectedType").field(arg0).finish(),
            Self::Load(arg0) => f.debug_tuple("Load").field(arg0).finish(),
        }
    }
}

pub trait VariantMaybeResourceExt {
    fn maybe_load_resource<R>(
        &self,
        cache_mode: CacheMode,
    ) -> Result<Gd<R>, MaybeLoadResourceError<R>>
    where
        R: Inherits<Resource>;
}

impl VariantMaybeResourceExt for Variant {
    fn maybe_load_resource<R>(
        &self,
        cache_mode: CacheMode,
    ) -> Result<Gd<R>, MaybeLoadResourceError<R>>
    where
        R: Inherits<Resource>,
    {
        match self.get_type() {
            VariantType::STRING => {
                let path = self
                    .try_to::<GString>()
                    .expect("should not have changed since we checked");
                ResourcePath::<R>::new(path)
                    .load(cache_mode)
                    .map_err(From::from)
            }
            VariantType::STRING_NAME => {
                let path = self
                    .try_to::<StringName>()
                    .expect("should not have changed since we checked");
                ResourcePath::<R>::from(&path)
                    .load(cache_mode)
                    .map_err(From::from)
            }
            VariantType::OBJECT => self
                .try_to::<Gd<R>>()
                .map_err(|_| MaybeLoadResourceError::UnexpectedType(self.clone())),
            VariantType::NIL => Err(MaybeLoadResourceError::Null),
            _ => Err(MaybeLoadResourceError::UnexpectedType(self.clone())),
        }
    }
}
