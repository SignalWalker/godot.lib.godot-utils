use godot::classes::{
    Node,
    class_macros::private::virtuals::{Xrvrs::Gd, ZipReader::Array},
};

/// [ArrayIter](godot::builtin::ArrayIter) but it owns the array.
pub(super) struct ChildrenIter {
    next: usize,
    nodes: Array<Gd<Node>>,
}

impl ChildrenIter {
    pub(super) const fn new(nodes: Array<Gd<Node>>) -> Self {
        Self { next: 0, nodes }
    }
}

impl Iterator for ChildrenIter {
    type Item = Gd<Node>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.next >= self.nodes.len() {
            return None;
        }
        let res = self.nodes.at(self.next);
        self.next += 1;
        Some(res)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let rem = self.nodes.len().saturating_sub(self.next);
        (rem, Some(rem))
    }
}
