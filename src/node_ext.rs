use godot::{
    classes::{
        Node,
        class_macros::private::virtuals::{Xrvrs::Gd, ZipReader::Array},
    },
    obj::{GodotClass, Inherits},
};

mod array_iter_owned;
mod node_tree_iter;

pub trait NodeExt {
    fn into_iter_tree(self) -> impl Iterator<Item = Gd<Node>>;
    fn into_iter_tree_of_type<T>(self) -> impl Iterator<Item = Gd<T>>
    where
        T: Inherits<Node>;

    fn find_ancestor_of_type<T>(&self) -> Option<Gd<T>>
    where
        T: Inherits<Node>;
}

pub trait NodeRefExt {}

impl<N> NodeExt for Gd<N>
where
    N: Inherits<Node>,
{
    fn into_iter_tree(self) -> impl Iterator<Item = Gd<Node>> {
        node_tree_iter::NodeTreeIter::new(self.upcast())
    }

    fn into_iter_tree_of_type<T>(self) -> impl Iterator<Item = Gd<T>>
    where
        T: Inherits<Node>,
    {
        self.into_iter_tree()
            .filter_map(|child| child.try_cast::<T>().ok())
    }

    fn find_ancestor_of_type<T>(&self) -> Option<Gd<T>>
    where
        T: Inherits<Node>,
    {
        let mut ancestor = self.upcast_ref().get_parent();
        while let Some(a) = ancestor {
            ancestor = match a.try_cast::<T>() {
                Ok(res) => return Some(res),
                Err(a) => a.get_parent(),
            };
        }
        None
    }
}

pub trait ArrayExt {
    type Element: GodotClass;
    fn into_iter_shared(self) -> impl Iterator<Item = Gd<Self::Element>>;

    fn into_iter_shared_of_type<T>(self) -> impl Iterator<Item = Gd<T>>
    where
        T: Inherits<Self::Element>;
}

impl<Element> ArrayExt for Array<Gd<Element>>
where
    Element: GodotClass,
{
    type Element = Element;
    fn into_iter_shared(self) -> impl Iterator<Item = Gd<Self::Element>> {
        array_iter_owned::ArrayIterOwned::new(self)
    }

    fn into_iter_shared_of_type<T>(self) -> impl Iterator<Item = Gd<T>>
    where
        T: Inherits<Self::Element>,
    {
        self.into_iter_shared()
            .filter_map(|child| child.try_cast::<T>().ok())
    }
}
