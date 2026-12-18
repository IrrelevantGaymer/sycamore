use std::ops::BitOr;

use rug::{Integer, Rational, ops::PowAssign};
use strum::VariantArray;

use crate::lexer::{atom::Atom, error::LexerError, tokens::{Assign, BinOpDiscs, CompDir, FloatType, IntType, Kwrd, Lit, OpMod, OpModKind, Tkn, UnOp}};

pub mod atom;
pub mod error;
pub mod tokens;

const OP_SYMS: &str = "+-*/%<>!=.,;:";
const DELIM_SYMS: &str = "()[]{}";
const VALID_IDENT_SYMBOLS: &str = "_`'";

pub fn lex<'file>(
    src: &str, 
    filename: &'file str
) -> (Box<[Atom<'file, Tkn>]>, Box<[LexerError<'file>]>) {
    let mut tkns = Vec::new();
    let mut errors = Vec::new();
    let mut j = 0;

    let (mut col, mut row) = (1, 1);

    let mut in_single_comment = false;
    let mut multi_comment_level = 0;

    //TODO: use char indices so we can grab substring slices for atom tokens
    let chars = src.chars().collect::<Box<[_]>>();

    //TODO: iterate over graphemes instead
    let mut i = 0;
    while i < chars.len() && j < 10000 {
        j += 1;
        
        if let Some(_) = lex_strs(&chars, &["\r\n", "\n"], &mut i, &mut col, ()) {
            col = 1;
            row += 1;
            in_single_comment = false;
        } else if !in_single_comment && let Some(_) = lex_str(&chars, "//", &mut i, &mut col, ()) {
            in_single_comment = true;
        } else if !in_single_comment && let Some(_) = lex_str(&chars, "/*", &mut i, &mut col, ()) {
            multi_comment_level += 1;
        } else if multi_comment_level > 0 && let Some(_) = lex_str(&chars, "*/", &mut i, &mut col, ()) {
            multi_comment_level -= 1;
        } else if in_single_comment || multi_comment_level > 0 {
            i += 1;
            col += 1;
        } else if chars[i].is_whitespace() {
            // println!("({col}, {row}) = whitespace");
            i += 1;
            col += 1;
        } else {
            // println!("({col}, {row}) = `{}`", &chars[i]);

            if let Some(tkn) = (lex_delims            (filename, &chars, &mut i, &mut col, row))
                .or_else(||     lex_bool_lit          (filename, &chars, &mut i, &mut col, row))
                .or_else(||     lex_float_lit         (&mut errors, filename, &chars, &mut i, &mut col, row))
                .or_else(||     lex_int_lit           (&mut errors, filename, &chars, &mut i, &mut col, row))
                .or_else(||     lex_char_lit          (filename, &chars, &mut i, &mut col, row))
                .or_else(||     lex_string_lit        (filename, &chars, &mut i, &mut col, row))
                .or_else(||     lex_assign_or_op      (filename, &chars, &mut i, &mut col, row))
                .or_else(||     lex_punct             (filename, &chars, &mut i, &mut col, row))
                .or_else(||     lex_kwrds             (filename, &chars, &mut i, &mut col, row))
                .or_else(||     lex_ident_label_or_tag(&mut errors, filename, &chars, &mut i, &mut col, row))
            {
                // println!("lexed {tkn:?}");
                tkns.push(tkn);
            } else {
                // println!("lexed invalid");
                tkns.push(Atom { value: Tkn::Invalid, col, row, filename });
                i += 1;
                col += 1;
            }
        }
    }

    return (tkns.into_boxed_slice(), errors.into_boxed_slice());
}

fn lex_str<T>(
    chars: &[char],
    str: &str,
    idx: &mut usize,
    col: &mut usize,
    value: T
) -> Option<T> {
    let src = &chars[*idx..];
    let comp = str.chars();
    if src.len() < str.len() {
        return None;
    }

    if src.iter().zip(comp.clone()).all(|(a, b)| *a == b) {
        let len = comp.count();
        *idx += len;
        *col += len;
        return Some(value);
    }
    return None;
}

fn lex_atom_from_str<'file, T>(
    filename: &'file str, 
    chars: &[char], 
    str: &str,
    idx: &mut usize,
    col: &mut usize,
    row: usize,
    value: T,
) -> Option<Atom<'file, T>> {
    let c = *col;
    return lex_str(chars, str, idx, col, value)
        .map(|value| Atom { filename, value, row, col: c});
}

fn lex_strs<T: Clone>(
    chars: &[char],
    strs: &[&str],
    idx: &mut usize,
    col: &mut usize,
    value: T,
) -> Option<T> {
    return strs
        .iter()
        .filter_map(|str| lex_str(chars, str, idx, col, value.clone()))
        .next();
}

fn lex_kwrds<'file>(
    filename: &'file str,
    chars: &[char],
    idx: &mut usize,
    col: &mut usize,
    row: usize,
) -> Option<Atom<'file, Tkn>> {
    let mut i = *idx;
    let mut c = *col;
    
    let Some(kwrd) = Kwrd::VARIANTS
        .iter()
        .filter_map(|kwrd| lex_atom_from_str(filename, chars, kwrd.get_key(), &mut i, &mut c, row, Tkn::Kwrd(kwrd.clone())))
        .next()
    else {
        return None;
    };

    if !chars[i].is_whitespace() && !OP_SYMS.contains(chars[i]) && !DELIM_SYMS.contains(chars[i]) {
        return None;
    }

    *idx = i;
    *col = c;

    return Some(kwrd);
}

fn lex_assign_or_op<'file>(
    filename: &'file str,
    chars: &[char],
    idx: &mut usize,
    col: &mut usize,
    row: usize
) -> Option<Atom<'file, Tkn>> {
    let c = *col;
    if let Some(bin_op) = BinOpDiscs::VARIANTS
        .iter()
        .filter_map(|op| lex_str(chars, op.get_key(), idx, col, op.clone()))
        .next()
    {
        let can_assign = bin_op.can_be_assignable();

        let bin_op = if bin_op.can_have_modifiers() {
            //TODO: provide better error messaging in the case that modifiers are in the wrong order
            let op_mod = OpModKind::VARIANTS
                .iter()
                .filter_map(|kind| lex_str(chars, kind.get_key(), idx, col, kind.clone().to_mod()))
                .fold(OpMod::NONE, BitOr::bitor);

            bin_op.to_op_with_mod(op_mod.clone())
        } else {
            bin_op.to_op_without_mod()
        };

        if can_assign && let Some(_) = lex_str(chars, "=", idx, col, ()) {
            return Some(Atom {
                filename, 
                row, 
                col: c, 
                value: Tkn::Assign(Assign { op: Some(bin_op) })
            });
        }
        return Some(Atom {
            filename, 
            row, 
            col: c, 
            value: Tkn::BinOp(bin_op)
        });
    }

    if let Some(un_op) = UnOp::VARIANTS
        .iter()
        .filter_map(|op| lex_atom_from_str(
            filename, 
            chars, 
            op.get_key(), 
            idx, 
            col, 
            row, 
            Tkn::UnOp(op.clone())
        ))
        .next() 
    {
        return Some(un_op);
    }

    return lex_atom_from_str(filename, chars, "=", idx, col, row, Tkn::Assign(Assign { op: None }));
}

fn lex_delims<'file>(
    filename: &'file str,
    chars: &[char],
    idx: &mut usize,
    col: &mut usize,
    row: usize
) -> Option<Atom<'file, Tkn>> {
    (lex_atom_from_str(filename, chars, "(",  idx, col, row, Tkn::OpenParen))
        .or_else(|| lex_atom_from_str(filename, chars, ")",  idx, col, row, Tkn::CloseParen))
        .or_else(|| lex_atom_from_str(filename, chars, "[",  idx, col, row, Tkn::OpenBracket))
        .or_else(|| lex_atom_from_str(filename, chars, "]`", idx, col, row, Tkn::UnsafeCloseBracket))
        .or_else(|| lex_atom_from_str(filename, chars, "]",  idx, col, row, Tkn::CloseBracket))
        .or_else(|| lex_atom_from_str(filename, chars, "{",  idx, col, row, Tkn::OpenBrace))
        .or_else(|| lex_atom_from_str(filename, chars, "}",  idx, col, row, Tkn::CloseBrace))
}

fn lex_punct<'file>(
    filename: &'file str,
    chars: &[char],
    idx: &mut usize,
    col: &mut usize,
    row: usize
) -> Option<Atom<'file, Tkn>> {
    (lex_atom_from_str(filename, chars, "::", idx, col, row, Tkn::DoubleColon))
        .or_else(|| lex_atom_from_str(filename, chars, ":", idx, col, row, Tkn::Colon))
        .or_else(|| lex_atom_from_str(filename, chars, ";", idx, col, row, Tkn::Semicolon))
        .or_else(|| lex_atom_from_str(filename, chars, ".", idx, col, row, Tkn::Dot))
        .or_else(|| lex_atom_from_str(filename, chars, ",", idx, col, row, Tkn::Comma))
        .or_else(|| lex_atom_from_str(filename, chars, "_", idx, col, row, Tkn::Discard))
        .or_else(|| lex_atom_from_str(filename, chars, "..", idx, col, row, Tkn::DiscardMany))
}

fn lex_bool_lit<'file>(
    filename: &'file str,
    chars: &[char],
    idx: &mut usize,
    col: &mut usize,
    row: usize,
) -> Option<Atom<'file, Tkn>> {
    let mut i = *idx;
    let mut c = *col;
    
    let Some(bool) = (lex_atom_from_str(filename, chars, "true", &mut i, &mut c, row, Tkn::Lit(Lit::Bool(true))))
        .or_else(||   lex_atom_from_str(filename, chars, "false", &mut i, &mut c, row, Tkn::Lit(Lit::Bool(false))))
    else {
        return None;
    };

    if !chars[i].is_whitespace() && !OP_SYMS.contains(chars[i]) && !DELIM_SYMS.contains(chars[i]) {
        return None;
    }

    *idx = i;
    *col = c;

    return Some(bool);
}

fn lex_float_lit<'file>(
    _accum_errors: &mut Vec<LexerError<'file>>,
    filename: &'file str,
    chars: &[char],
    idx: &mut usize,
    col: &mut usize,
    row: usize,
) -> Option<Atom<'file, Tkn>> {
    let mut i = *idx;
    let mut c = *col;
    let start_c = c;

    // println!("parsing float: i = {i}, char = {}", &chars[i]);

    let is_neg = lex_str(chars, "-", &mut i, &mut c, ()).is_some();

    let mut num = Integer::ZERO;
    let mut den = Integer::ONE.clone();
    let mut has_before = false;
    let mut has_after = false;

    //Before `.`
    while i < chars.len() {
        if let Some(digit) = chars[i].to_digit(10) {
            has_before = true;
            num *= 10;
            num += digit;
            i += 1;
            c += 1;
            continue;
        } else if chars[i] == '.' {
            i += 1;
            c += 1;
            break;
        }
        // println!("invalid before `.`");
        return None;
    }

    //After `.`
    while i < chars.len() {
        if let Some(digit) = chars[i].to_digit(10) {
            has_after = true;
            num *= 10;
            num += digit;
            den *= 10;
            i += 1;
            c += 1;
            continue;
        }
        break;
    }

    // println!("new num = {num}");
    // println!("den = {den}");

    if chars[i].to_lowercase().to_string() == "e" {
        i += 1;
        c += 1;
        let mut is_neg = false;
        if chars[i] == '-' {
            is_neg = true;
            i += 1;
            c += 1;
        }
        let mut exponent = 0;
        while i < chars.len() {
            if let Some(digit) = chars[i].to_digit(10) {
                exponent *= 10;
                exponent += digit;
                i += 1;
                c += 1;
                continue;
            }
            break;
        }
        // println!("exponent = {exponent}");
        if is_neg {
            den.pow_assign(exponent);
        } else {
            num.pow_assign(exponent);
        }
    }

    if is_neg {
        num *= -1;
    }

    let float_type = (lex_str(chars, "f32", &mut i, &mut c, FloatType::F32))
        .or_else(|| lex_str(chars, "f64", &mut i, &mut c, FloatType::F64))
        .unwrap_or(FloatType::AmbiguousFloat);
    //TODO: check if value is in valid range for float_type

    if !has_before && !has_after {
        // println!("oh no, my floating point number.. it's broken");
        return None;
    }

    // println!("after char at ({}, {}) = `{}`", row, c, &chars[i]);
    let is_valid_after_char = chars[i].is_whitespace() || 
        chars[i] != '.' || 
        OP_SYMS.contains(chars[i]) ||
        DELIM_SYMS.contains(chars[i]);
    if !has_after && !is_valid_after_char {
        // println!("bbbbbbbbbbbbbbb");
        return None;
    }

    let is_valid_after_char = chars[i].is_whitespace() || 
        OP_SYMS.contains(chars[i]) ||
        DELIM_SYMS.contains(chars[i]);
    if has_after && !is_valid_after_char {
        // println!("aaaaaaaaaaaaaa");
        return None;
    }

    *idx = i;
    *col = c;

    return Some(Atom {
        value: Tkn::Lit(Lit::Float(Rational::from((num, den)), float_type)),
        row,
        col: start_c,
        filename
    });
}

fn lex_int_lit<'file>(
    _accum_errors: &mut Vec<LexerError<'file>>,
    filename: &'file str,
    chars: &[char],
    idx: &mut usize,
    col: &mut usize,
    row: usize,
) -> Option<Atom<'file, Tkn>> {
    let mut i = *idx;
    let mut c = *col;
    let start_c = c;

    let is_neg = lex_str(chars, "-", &mut i, &mut c, ()).is_some();

    let radix = if let Some(_) = lex_str(chars, "0b", &mut i, &mut c, ()) {
        2
    } else if let Some(_) = lex_str(chars, "0o", &mut i, &mut c, ()) {
        8
    } else if let Some(_) = lex_str(chars, "0x", &mut i, &mut c, ()) {
        16
    } else {
        10
    };

    if !chars[i].is_digit(radix) {
        return None;
    }

    
    let mut num = Integer::ZERO;
    while i < chars.len() {
        if chars[i] == '_' {
            i += 1;
            c += 1;
            continue;
        }

        if let Some(digit) = chars[i].to_digit(radix) {
            num *= radix as i32;
            num += digit as i32;
            i += 1;
            c += 1;
            continue;
        }
        
        break;
    }

    num *= if is_neg { -1 } else { 1 };

    let int_type = (lex_str(chars, "s8", &mut i, &mut c, IntType::S8))
        .or_else(|| lex_str(chars, "s16", &mut i, &mut c, IntType::S16))
        .or_else(|| lex_str(chars, "s32", &mut i, &mut c, IntType::S32))
        .or_else(|| lex_str(chars, "s64", &mut i, &mut c, IntType::S64))
        .or_else(|| lex_str(chars, "s128", &mut i, &mut c, IntType::S128))
        .or_else(|| lex_str(chars, "sint", &mut i, &mut c, IntType::SInt))
        .or_else(|| lex_str(chars, "u8", &mut i, &mut c, IntType::U8))
        .or_else(|| lex_str(chars, "u16", &mut i, &mut c, IntType::U16))
        .or_else(|| lex_str(chars, "u32", &mut i, &mut c, IntType::U32))
        .or_else(|| lex_str(chars, "u64", &mut i, &mut c, IntType::U64))
        .or_else(|| lex_str(chars, "u128", &mut i, &mut c, IntType::U128))
        .or_else(|| lex_str(chars, "uint", &mut i, &mut c, IntType::UInt))
        .or_else(|| is_neg.then_some(IntType::SignedAmbiguous))
        .unwrap_or(IntType::UnsignedAmbiguous);
    // println!("int_type = {int_type:?}");
    //TODO: check if value is in valid range for int_type

    let is_valid_after_char = chars[i].is_whitespace() || 
        OP_SYMS.contains(chars[i]) ||
        DELIM_SYMS.contains(chars[i]);
    if !is_valid_after_char {
        // println!("oopsie");
        return None;
    }

    *idx = i;
    *col = c;

    return Some(Atom {
        value: Tkn::Lit(Lit::Int(num, int_type)),
        row,
        col: start_c,
        filename
    });
}

fn lex_char_lit<'file>(
    filename: &'file str,
    chars: &[char],
    idx: &mut usize,
    col: &mut usize,
    row: usize
) -> Option<Atom<'file, Tkn>> {
    let mut i = *idx;
    let mut c = *col;
    let start_c = c;

    lex_str(chars, CompDir::Char.get_key(), &mut i, &mut c, ())?;

    while i < chars.len() && chars[i].is_whitespace() {
        i += 1;
        c += 1;
    }

    let string = lex_basic_string_lit(chars, idx, col)?;
    let mut chars = string.chars();

    *idx = i;
    *col = c;
    
    // string is empty
    let Some(char) = chars.next() else {
        return Some(Atom {
            value: Tkn::Lit(Lit::InvalidChar),
            row, 
            col: start_c,
            filename
        });
    };

    // string has more than one char
    if let Some(_) = chars.next() {
        return Some(Atom {
            value: Tkn::Lit(Lit::InvalidChar),
            row,
            col: start_c,
            filename
        });
    }
    
    return Some(Atom {
        value: Tkn::Lit(Lit::Char(char)),
        row,
        col: start_c,
        filename
    });
}

fn lex_string_lit<'file>(
    filename: &'file str,
    chars: &[char],
    idx: &mut usize,
    col: &mut usize,
    row: usize
) -> Option<Atom<'file, Tkn>> {
    let mut i = *idx;
    let mut c = *col;
    let start_c = c;

    let is_c_string = lex_str(chars, CompDir::StringC.get_key(), &mut i, &mut c, ()).is_some();

    if is_c_string {
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
            c += 1;
        }
    }

    //TODO lex_join_string
    let string = lex_raw_string_lit(chars, &mut i, &mut c)
        .or_else(|| lex_basic_string_lit(chars, &mut i, &mut c))?;

    *idx = i;
    *col = c;

    return Some(Atom {
        value: if is_c_string { 
            Tkn::Lit(Lit::CString(string)) 
        } else { 
            Tkn::Lit(Lit::String(string)) 
        },
        row,
        col: start_c,
        filename
    });
}

fn lex_basic_string_lit<'file>(
    chars: &[char],
    idx: &mut usize,
    col: &mut usize
) -> Option<String> {
    let mut i = *idx;
    let mut c = *col;
    
    lex_str(chars, "\"", &mut i, &mut c, ())?;

    let mut string = String::new();
    while i < chars.len() {
        if let Some(_) = lex_str(chars, "\"", &mut i, &mut c, ()) {
            *idx = i;
            *col = c;
            
            return Some(string);
        } else if let Some(char) = (lex_str(chars, "\\\"", &mut i, &mut c, '\"'))
            .or_else(||             lex_str(chars, "\\\t", &mut i, &mut c, '\t'))
            .or_else(||             lex_str(chars, "\\\r", &mut i, &mut c, '\r'))
            .or_else(||             lex_str(chars, "\\\n", &mut i, &mut c, '\n'))
            .or_else(||             lex_str(chars, "\\\\", &mut i, &mut c, '\\'))
        {
            string.push(char);
            continue;
        }
        //TODO: add more escape codes, especially for unicode

        string.push(chars[i]);
        i += 1;
        c += 1;
    }

    return None;
}

fn lex_raw_string_lit<'file>(
    chars: &[char],
    idx: &mut usize,
    col: &mut usize,
) -> Option<String> {
    let mut i = *idx;
    let mut c = *col;

    let Some(_) = lex_str(chars, CompDir::StringRaw.get_key(), &mut i, &mut c, ()) else {
        return None;
    }; 
        
    while i < chars.len() && chars[i].is_whitespace() {
        i += 1;
        c += 1;
    }
    
    let mut pounds = 0; 
    while i < chars.len() && chars[i] == '#' {
        pounds += 1;
        i += 1;
        c += 1;
    }
    
    lex_str(chars, "\"", &mut i, &mut c, ())?;

    let start = i;
    while i < chars.len() {
        let end = i;
        if chars[i] != '"' {
            i += 1;
            c += 1;
            continue;
        }

        i += 1;
        c += 1;

        let mut j = i;
        let mut c_prime = c;
        let mut count = 0;
        while count < pounds && j < chars.len() && chars[j] == '#' {
            j += 1;
            c_prime += 1;
            count += 1;
        }

        if count != pounds {
            continue;
        }

        *idx = j;
        *col = c_prime;

        return Some(chars[start..=end].iter().collect());
    }

    return None;
}

fn lex_ident_label_or_tag<'file>(
    accum_errors: &mut Vec<LexerError<'file>>,
    filename: &'file str,
    chars: &[char],
    idx: &mut usize,
    col: &mut usize,
    row: usize,
) -> Option<Atom<'file, Tkn>> {
    let mut i = *idx;
    let mut c = *col;    

    enum Lexing {
        Ident,
        Label,
        Tag,
    }

    let start = i;

    let lexing = match chars[i] {
        '\'' => {
            i += 1;
            c += 1;
            Lexing::Label
        },
        '#'  => {
            i += 1;
            c += 1;
            if chars[i] == '=' {
                i += 1;
                c += 1;
            }
            Lexing::Tag
        },
        _    => Lexing::Ident,
    };

    while i < chars.len() {
        if chars[i].is_alphanumeric() || VALID_IDENT_SYMBOLS.contains(chars[i]) {
            i += 1;
            c += 1;
            continue;
        }

        break;
    }

    if let Lexing::Tag = lexing && chars[i] == '!' {
        i += 1;
        c += 1;
    }

    if !chars[i].is_whitespace() && !OP_SYMS.contains(chars[i]) && !DELIM_SYMS.contains(chars[i]) {
        return None;
    }

    let ident = chars[start..i].iter().collect::<String>();

    *idx = i;
    *col = c;

    if chars[start].is_digit(10) || VALID_IDENT_SYMBOLS.contains(chars[start]) {
        accum_errors.push(LexerError::InvalidIdentifierStart { 
            at: Atom {
                value: ident.clone(),
                row,
                col: *col,
                filename
            }, 
            start_char: chars[start] 
        });
    }

    return Some(Atom {
        value: match lexing {
            Lexing::Ident => Tkn::Ident(ident),
            Lexing::Label => Tkn::Label(ident),
            Lexing::Tag => Tkn::Label(ident),
        },
        row,
        col: *col,
        filename
    });
}