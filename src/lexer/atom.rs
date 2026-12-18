use std::fmt::Debug;

#[derive(Clone)]
pub struct Atom<'file, T> {
    pub value: T,
    pub row: usize,
    pub col: usize,
    pub filename: &'file str,
}

impl<'file, T> Atom<'file, T> {
    pub fn map<F, U>(self, f: F) -> Atom<'file, U> where F: Fn(T) -> U {
        let Atom { value: t, row, col, filename} = self;
        let u = f(t);
        return Atom { value: u, row, col, filename };
    }
}

impl<T> Debug for Atom<'_, T> where T: Debug {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Atom { filename, row, col, value } = self;

        write!(f, "{filename}:{row}:{col}: {value:?}")
    }
}