use sycamore::lexer::lex;

fn main() {
    let mut args = std::env::args();

    let _program = args.next();

    let Some(path) = args.next() else {
        println!("ERROR: Expected a path");
        return;
    };

    let src = match std::fs::read_to_string(&path) {
        Ok(src) => src,
        Err(err) => {
            println!("ERROR: {err}");
            return;
        }
    };

    let (tkns, errors) = lex(&src, &path);

    if !errors.is_empty() {
        println!("ERRORS");
        for error in errors {
            println!("{error:?}");
        }
        println!();
    }


    for tkn in tkns {
        println!("{tkn:?}");
    }
}
