use godot::{
    classes::{
        Node,
        class_macros::private::virtuals::{Xrvrs::Gd, ZipReader::Array},
    },
    obj::Inherits,
};

mod children_iter;

pub trait NodeArrayExt {
    fn into_iter_shared(self) -> impl Iterator<Item = Gd<Node>>;

    /// Iterate over the specifically-typed children of the given node.
    fn into_iter_shared_of_type<T>(self) -> impl Iterator<Item = Gd<T>>
    where
        T: Inherits<Node>;
}

impl NodeArrayExt for Array<Gd<Node>> {
    fn into_iter_shared(self) -> impl Iterator<Item = Gd<Node>> {
        children_iter::ChildrenIter::new(self)
    }

    fn into_iter_shared_of_type<T>(self) -> impl Iterator<Item = Gd<T>>
    where
        T: Inherits<Node>,
    {
        self.into_iter_shared()
            .filter_map(|child| child.try_cast::<T>().ok())
    }
}
