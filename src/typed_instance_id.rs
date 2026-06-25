use std::marker::PhantomData;

use godot::{
    classes::class_macros::private::virtuals::Xrvrs::Gd,
    meta::{FromGodot, GodotConvert, ToGodot, conv::ByValue, error::ConvertError},
    obj::{GodotClass, InstanceId},
};

#[derive(Debug)]
#[repr(transparent)]
pub struct TypedInstanceId<T>(InstanceId, PhantomData<T>);

impl<T: GodotClass> std::fmt::Display for TypedInstanceId<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", T::class_id().to_cow_str(), self.0)
    }
}

impl<T> GodotConvert for TypedInstanceId<T> {
    type Via = <godot::prelude::InstanceId as godot::meta::GodotConvert>::Via;

    #[inline]
    fn godot_shape() -> godot::meta::shape::GodotShape {
        InstanceId::godot_shape()
    }
}

impl<T> ToGodot for TypedInstanceId<T> {
    type Pass = ByValue;

    #[inline]
    fn to_godot(&self) -> godot::meta::ToArg<'_, Self::Via, Self::Pass> {
        self.0.to_godot()
    }

    #[inline]
    fn to_godot_owned(&self) -> Self::Via {
        self.0.to_godot_owned()
    }

    #[inline]
    fn to_variant(&self) -> godot::classes::class_macros::private::virtuals::ZipReader::Variant {
        self.0.to_variant()
    }
}

impl<T: GodotClass> FromGodot for TypedInstanceId<T> {
    fn try_from_godot(via: Self::Via) -> Result<Self, ConvertError> {
        let id = InstanceId::try_from_godot(via)?;
        // ensure the id corresponds to an object of the expected type
        let _ = Gd::<T>::try_from_instance_id(id)?;
        Ok(Self(id, PhantomData))
    }

    fn from_godot(via: Self::Via) -> Self {
        Self(InstanceId::from_godot(via), PhantomData)
    }

    fn try_from_variant(
        variant: &godot::classes::class_macros::private::virtuals::ZipReader::Variant,
    ) -> Result<Self, ConvertError> {
        let id = InstanceId::try_from_variant(variant)?;
        // ensure the id corresponds to a an object of the expected type
        let _ = Gd::<T>::try_from_instance_id(id)?;
        Ok(Self(id, PhantomData))
    }

    fn from_variant(
        variant: &godot::classes::class_macros::private::virtuals::ZipReader::Variant,
    ) -> Self {
        Self(InstanceId::from_variant(variant), PhantomData)
    }
}

impl<T> From<TypedInstanceId<T>> for InstanceId {
    #[inline]
    fn from(value: TypedInstanceId<T>) -> Self {
        value.0
    }
}

impl<T: GodotClass> TryFrom<Gd<T>> for TypedInstanceId<T> {
    type Error = ();

    fn try_from(value: Gd<T>) -> Result<Self, Self::Error> {
        Self::from_gd(&value).ok_or(())
    }
}

impl<'gd, T: GodotClass> TryFrom<&'gd Gd<T>> for TypedInstanceId<T> {
    type Error = ();

    fn try_from(value: &'gd Gd<T>) -> Result<Self, Self::Error> {
        Self::from_gd(value).ok_or(())
    }
}

impl<T> PartialEq for TypedInstanceId<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<T> PartialEq<InstanceId> for TypedInstanceId<T> {
    fn eq(&self, other: &InstanceId) -> bool {
        self.0 == *other
    }
}

impl<T> PartialEq<TypedInstanceId<T>> for InstanceId {
    fn eq(&self, other: &TypedInstanceId<T>) -> bool {
        *self == other.0
    }
}

impl<T: GodotClass> PartialEq<Gd<T>> for TypedInstanceId<T> {
    fn eq(&self, other: &Gd<T>) -> bool {
        self.0 == other.instance_id()
    }
}

impl<T: GodotClass> PartialEq<TypedInstanceId<T>> for Gd<T> {
    fn eq(&self, other: &TypedInstanceId<T>) -> bool {
        self.instance_id() == other.0
    }
}

impl<T> Eq for TypedInstanceId<T> {}

impl<T> Clone for TypedInstanceId<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for TypedInstanceId<T> {}

impl<T> std::hash::Hash for TypedInstanceId<T> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<T: GodotClass> TypedInstanceId<T> {
    pub fn from_gd(obj: &Gd<T>) -> Option<Self> {
        if !obj.is_instance_valid() {
            None
        } else {
            Some(Self(obj.instance_id(), PhantomData))
        }
    }

    pub fn get(self) -> Result<Gd<T>, ConvertError> {
        Gd::<T>::try_from_instance_id(self.0)
    }

    #[inline]
    pub const fn id(self) -> InstanceId {
        self.0
    }
}
