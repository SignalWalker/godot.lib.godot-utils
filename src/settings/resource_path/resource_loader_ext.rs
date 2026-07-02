use godot::{
    classes::{
        Resource, ResourceLoader, class_macros::private::virtuals::Xrvrs::Gd,
        resource_loader::CacheMode,
    },
    obj::{GodotClass, Inherits},
};

use crate::settings::ResourcePath;

impl<R> ResourcePath<R> {
    pub fn load(&self, cache_mode: CacheMode) -> Result<Gd<R>, LoadResourcePathError<R>>
    where
        R: GodotClass + Inherits<Resource>,
    {
        <ResourceLoader as godot::obj::Singleton>::singleton().load_resource_path(self, cache_mode)
    }
}

#[derive(thiserror::Error)]
pub enum LoadResourcePathError<Res: GodotClass> {
    #[error("expected resource of class {expected}, found {0}", expected = Res::class_id())]
    UnrecognizedType(Gd<Resource>),
    #[error("no resource found at path {0}")]
    Missing(ResourcePath<Res>),
}

impl<R> std::fmt::Debug for LoadResourcePathError<R>
where
    R: GodotClass,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnrecognizedType(arg0) => f.debug_tuple("UnrecognizedType").field(arg0).finish(),
            Self::Missing(arg0) => f.debug_tuple("Missing").field(arg0).finish(),
        }
    }
}

pub trait ResourceLoaderExt {
    fn load_resource_path<Res>(
        &mut self,
        path: &ResourcePath<Res>,
        cache_mode: CacheMode,
    ) -> Result<Gd<Res>, LoadResourcePathError<Res>>
    where
        Res: GodotClass + Inherits<Resource>;
}

impl ResourceLoaderExt for ResourceLoader {
    fn load_resource_path<Res>(
        &mut self,
        path: &ResourcePath<Res>,
        cache_mode: CacheMode,
    ) -> Result<Gd<Res>, LoadResourcePathError<Res>>
    where
        Res: GodotClass + Inherits<Resource>,
    {
        self.load_ex(&path.path)
            .type_hint(&Res::class_id().to_gstring())
            .cache_mode(cache_mode)
            .done()
            .ok_or_else(|| LoadResourcePathError::Missing(path.clone()))
            .and_then(|res| {
                res.try_cast::<Res>()
                    .map_err(LoadResourcePathError::UnrecognizedType)
            })
    }
}
