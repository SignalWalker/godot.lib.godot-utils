use std::collections::VecDeque;

use godot::classes::{Node, class_macros::private::virtuals::Xrvrs::Gd};

use crate::node_ext::array_iter_owned::ArrayIterOwned;

pub(super) struct NodeTreeIter {
    root: Option<Gd<Node>>,
    iter_queue: VecDeque<ArrayIterOwned<Node>>,
}

impl NodeTreeIter {
    pub fn new(root: Gd<Node>) -> Self {
        Self {
            root: Some(root),
            iter_queue: Default::default(),
        }
    }
}

impl Iterator for NodeTreeIter {
    type Item = Gd<Node>;

    fn next(&mut self) -> Option<Self::Item> {
        // breadth-first iteration

        // root first...
        if let Some(root) = self.root.take() {
            self.iter_queue
                .push_back(ArrayIterOwned::new(root.get_children()));
            return Some(root);
        }
        // loop through iterators in the queue, discarding empty ones...
        while let Some(mut iter) = self.iter_queue.pop_front() {
            // pop the next child node...
            if let Some(next_child) = iter.next() {
                // return the iterator to the front of the queue...
                self.iter_queue.push_front(iter);
                // push an iterator over the child's children to the end of the queue...
                self.iter_queue
                    .push_back(ArrayIterOwned::new(next_child.get_children()));
                // return the child
                return Some(next_child);
            }
        }
        // we're done for real
        None
    }
}
