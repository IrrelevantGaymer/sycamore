use crate::lexer::atom::Atom;

#[derive(Clone, Debug)]
pub enum LexerError<'file> {
    InvalidIdentifierStart {
        at: Atom<'file, String>,
        start_char: char,
    },
    InvalidIntegerLiteral {
        // TODO
    },
    InvalidFloatLiteral {
        // TODO
    }
}