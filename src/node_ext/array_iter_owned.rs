use godot::{
    classes::class_macros::private::virtuals::{Xrvrs::Gd, ZipReader::Array},
    obj::GodotClass,
};

/// [ArrayIter](godot::builtin::ArrayIter) but it owns the array.
pub(super) struct ArrayIterOwned<Element>
where
    Element: GodotClass,
{
    next: usize,
    elements: Array<Gd<Element>>,
}

impl<El> ArrayIterOwned<El>
where
    El: GodotClass,
{
    pub(super) const fn new(elements: Array<Gd<El>>) -> Self {
        Self { next: 0, elements }
    }
}

impl<El> Iterator for ArrayIterOwned<El>
where
    El: GodotClass,
{
    type Item = Gd<El>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.next >= self.elements.len() {
            return None;
        }
        let res = self.elements.at(self.next);
        self.next += 1;
        Some(res)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let rem = self.elements.len().saturating_sub(self.next);
        (rem, Some(rem))
    }
}
