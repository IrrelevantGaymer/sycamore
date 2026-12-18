use std::ops::BitOr;

use rug::{Integer, Rational};
use strum_macros::{EnumDiscriminants, VariantArray};

pub type Tkn = Token;
#[derive(Clone, Debug)]
pub enum Token {
    Kwrd(Kwrd),
    Lit(Lit),
    UnOp(UnOp),
    BinOp(BinOp),
    Assign(Assign),

    /// (
    OpenParen,
    /// )
    CloseParen,
    /// [
    OpenBracket,
    /// ]
    CloseBracket,
    /// ]`
    UnsafeCloseBracket,
    /// {
    OpenBrace,
    /// }
    CloseBrace,

    /// :
    Colon,
    /// ::
    DoubleColon,
    /// ;
    Semicolon,
    /// .
    Dot,
    /// ,
    Comma,

    //TODO make reference from src instead of owned
    Ident(String),
    /// 'label
    Label(String),
    /// #tag
    Tag(String),
    /// _
    Discard,
    /// ..
    DiscardMany,
    
    Invalid,
}

pub type Kwrd = Keyword;
#[derive(Clone, Debug, VariantArray)]
pub enum Keyword {
    /// fn
    Fn,
    /// type
    Type,
    /// struct
    Struct,
    /// enum
    Enum,
    /// let
    Let,
    /// mut
    Mut,
    /// shdw
    Shdw,
    /// unused
    Unused,
    /// alias
    Alias,
    /// if
    If,
    /// else
    Else,
    /// match
    Match,
    /// is
    Is,
    /// where
    Where,
    /// rec
    Rec,
    /// return
    Return,
}

impl Kwrd {
    pub fn get_key(&self) -> &'static str {
        match self {
            Self::Fn           => "fn",
            Self::Type         => "type",
            Self::Struct       => "struct",
            Self::Enum         => "enum",
            Self::Let          => "let",
            Self::Mut          => "mut",
            Self::Shdw         => "shdw",
            Self::Unused       => "unused",
            Self::Alias        => "alias",
            Self::If           => "if",
            Self::Else         => "else",
            Self::Match        => "match",
            Self::Is           => "is",
            Self::Where        => "where",
            Self::Rec          => "rec",
            Self::Return       => "return",
        }
    }
}

pub type CompDir = CompilerDirective;
pub enum CompilerDirective {
    /// $chr
    Char,
    /// $string_join
    StringJoin,
    /// $string_unjoin
    StringUnjoin,
    /// $string_raw
    StringRaw,
    /// $string_c
    StringC,
    /// $iota
    Iota,
    /// $iota_set
    IotaSet,
}

impl CompDir {
    pub fn get_key(&self) -> &'static str {
        match self {
            Self::Char         => "$char",
            Self::StringJoin   => "$string_join",
            Self::StringUnjoin => "$string_unjoin",
            Self::StringRaw    => "$string_raw",
            Self::StringC      => "$string_c",
            Self::Iota         => "$iota",
            Self::IotaSet      => "$iota_set",
        }
    }
}

pub type Lit = Literal;
#[derive(Clone, Debug)]
pub enum Literal {
    Int(Integer, IntType), 
    InvalidInt,
    Float(Rational, FloatType),
    InvalidFloat, 

    Bool(bool),
    // TODO: Instead of storing a String or CString, store an index into a table of strings 
    String(String),
    CString(String),
    Char(char),
    InvalidChar
}

#[derive(Clone, Debug)]
pub enum IntType {
    S8, S16, S32, S64, S128, SInt, 
    U8, U16, U32, U64, U128, UInt,
    SignedAmbiguous, UnsignedAmbiguous
}

#[derive(Clone, Debug)]
pub enum FloatType {
    F32, F64, AmbiguousFloat
}

pub type UnOp = UnaryOperator;
#[derive(Clone, Debug, VariantArray)]
pub enum UnaryOperator {
    /// ^
    Deref,
    /// @
    Ref,
    /// !
    Into,
    /// ~
    Not,
}

impl UnOp {
    pub fn get_key(&self) -> &'static str {
        match self {
            UnaryOperator::Deref => "^",
            UnaryOperator::Ref => "@",
            UnaryOperator::Into => "!",
            UnaryOperator::Not => "~",
        }
    }
}

pub type BinOp = BinaryOperator;
pub type BinOpDiscs = BinaryOperatorDiscriminants;
#[derive(Clone, Debug, EnumDiscriminants)]
#[strum_discriminants(derive(VariantArray))]
pub enum BinaryOperator {
    /// +
    Plus(OpMod),
    /// - 
    Minus(OpMod),
    /// * 
    Multiply(OpMod),
    /// / 
    Divide(OpMod),
    /// % 
    Modulo(OpMod),
    /// %% 
    Remainder(OpMod),

    /// <<
    LeftShift(OpMod),
    /// >> 
    RightShift(OpMod),
    /// <<% 
    LeftShiftCycle(OpMod),
    /// >>% 
    RightShiftCycle(OpMod),
    /// & 
    BitwiseAnd(OpMod),
    /// | 
    BitwiseOr(OpMod),
    /// </> 
    Xor(OpMod),

    /// <
    LessThan,
    /// > 
    GreaterThan,
    /// <= 
    LessThanOrEqualTo,
    /// >= 
    GreaterThanOrEqualTo, 
    /// ==
    Equals,
    /// != 
    NotEquals,
    /// &&
    LogicAnd,
    /// ||
    LogicOr,

    /// =>
    Arrow,
    
    /// ..<
    RangeExclusive,
    /// ..=
    RangeInclusive,
    /// <..<
    RangeNextExclusive,
    /// <..=
    RangeNextInclusive,
}

impl BinOpDiscs {
    pub fn can_have_modifiers(&self) -> bool {
        if matches!(self, 
            Self::Plus       | Self::Minus      | Self::Multiply       | 
            Self::Divide     | Self::Modulo     | Self::Remainder      |
            Self::LeftShift  | Self::RightShift | Self::LeftShiftCycle | Self::RightShiftCycle | 
            Self::BitwiseAnd | Self::BitwiseOr  | Self::Xor
        ) {
            return true;
        }
        return false;
    }

    pub fn can_be_assignable(&self) -> bool {
        if matches!(self, 
            Self::Plus       | Self::Minus      | Self::Multiply       | 
            Self::Divide     | Self::Modulo     | Self::Remainder      |
            Self::LeftShift  | Self::RightShift | Self::LeftShiftCycle | Self::RightShiftCycle | 
            Self::BitwiseAnd | Self::BitwiseOr  | Self::Xor
        ) {
            return true;
        }
        return false;
    }

    pub fn get_key(&self) -> &'static str {
        match self {
            Self::Plus                 => "+",
            Self::Minus                => "-",
            Self::Multiply             => "*",
            Self::Divide               => "/",
            Self::Modulo               => "%",
            Self::Remainder            => "%%",
            Self::LeftShift            => "<<",
            Self::RightShift           => ">>",
            Self::LeftShiftCycle       => "<<%",
            Self::RightShiftCycle      => ">>%",
            Self::BitwiseAnd           => "&",
            Self::BitwiseOr            => "|",
            Self::Xor                  => "</>",
            Self::LessThan             => "<",
            Self::GreaterThan          => ">",
            Self::LessThanOrEqualTo    => "<=",
            Self::GreaterThanOrEqualTo => ">=",
            Self::Equals               => "==",
            Self::NotEquals            => "!=",
            Self::LogicAnd             => "&&",
            Self::LogicOr              => "||",
            Self::Arrow                => "=>",
            Self::RangeExclusive       => "..<",
            Self::RangeInclusive       => "..=",
            Self::RangeNextExclusive   => "<..<",
            Self::RangeNextInclusive   => "<..=",
        }
    }

    pub fn to_op_with_mod(self, op_mod: OpMod) -> BinOp {
        match self {
            Self::Plus            => BinOp::Plus(op_mod),
            Self::Minus           => BinOp::Minus(op_mod),
            Self::Multiply        => BinOp::Multiply(op_mod),
            Self::Divide          => BinOp::Divide(op_mod),
            Self::Modulo          => BinOp::Modulo(op_mod),
            Self::Remainder       => BinOp::Remainder(op_mod),
            Self::LeftShift       => BinOp::LeftShift(op_mod),
            Self::RightShift      => BinOp::RightShift(op_mod),
            Self::LeftShiftCycle  => BinOp::LeftShiftCycle(op_mod),
            Self::RightShiftCycle => BinOp::RightShiftCycle(op_mod),
            Self::BitwiseAnd      => BinOp::BitwiseAnd(op_mod),
            Self::BitwiseOr       => BinOp::BitwiseOr(op_mod),
            Self::Xor             => BinOp::Xor(op_mod),
            _ => panic!()
        }
    }

    pub fn to_op_without_mod(self) -> BinOp {
        match self {
            Self::LessThan             => BinOp::LessThan,
            Self::GreaterThan          => BinOp::GreaterThan,
            Self::LessThanOrEqualTo    => BinOp::LessThanOrEqualTo,
            Self::GreaterThanOrEqualTo => BinOp::GreaterThanOrEqualTo,
            Self::Equals               => BinOp::Equals,
            Self::NotEquals            => BinOp::NotEquals,
            Self::LogicAnd             => BinOp::LogicAnd,
            Self::LogicOr              => BinOp::LogicOr,
            Self::Arrow                => BinOp::Arrow,
            Self::RangeExclusive       => BinOp::RangeExclusive,
            Self::RangeInclusive       => BinOp::RangeInclusive,
            Self::RangeNextExclusive   => BinOp::RangeNextExclusive,
            Self::RangeNextInclusive   => BinOp::RangeNextInclusive,
            _ => panic!()
        }
    }
}

pub type OpMod = OperatorModifier;
#[derive(Clone, Debug)]
pub struct OperatorModifier(u8);

impl OperatorModifier {
    const GROUP_MODIFIER_MASK  : u8   = 0b0000_0001;
    const FLOAT_MODIFIER_MASK  : u8   = 0b0000_0010;
    const UNSAFE_MODIFIER_MASK : u8   = 0b0000_0100;
    const CUSTOM_MODIFIER_MASK : u8   = 0b0000_1000;

    pub const NONE: Self = OperatorModifier(0);
    
    pub fn new() -> Self {
        OperatorModifier(0)
    }

    pub fn from_mods(group_mod: bool, float_mod: bool, unsafe_mod: bool, custom_mod: bool) -> Self {
        let group_mod  = if group_mod  { Self::GROUP_MODIFIER_MASK  } else { 0 };
        let float_mod  = if float_mod  { Self::FLOAT_MODIFIER_MASK  } else { 0 };
        let unsafe_mod = if unsafe_mod { Self::UNSAFE_MODIFIER_MASK } else { 0 };
        let custom_mod = if custom_mod { Self::CUSTOM_MODIFIER_MASK } else { 0 };

        return OperatorModifier(group_mod | float_mod | unsafe_mod | custom_mod);
    }

    pub fn with_group(mut self) -> Self {
        self.0 |= Self::GROUP_MODIFIER_MASK;
        return self;
    }

    pub fn with_float(mut self) -> Self {
        self.0 |= Self::FLOAT_MODIFIER_MASK;
        return self;
    }

    pub fn with_unsafe(mut self) -> Self {
        self.0 |= Self::UNSAFE_MODIFIER_MASK;
        return self;
    }

    pub fn with_custom(mut self) -> Self {
        self.0 |= Self::CUSTOM_MODIFIER_MASK;
        return self;
    }

    pub fn is_group(&self) -> bool {
        self.0 & Self::GROUP_MODIFIER_MASK != 0
    }

    pub fn is_float(&self) -> bool {
        self.0 & Self::FLOAT_MODIFIER_MASK != 0
    }

    pub fn is_unsafe(&self) -> bool {
        self.0 & Self::UNSAFE_MODIFIER_MASK != 0
    }

    pub fn is_custom(&self) -> bool {
        self.0 & Self::CUSTOM_MODIFIER_MASK != 0
    }
}

impl BitOr for OpMod {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        OperatorModifier(self.0 | rhs.0)
    }
}

pub type OpModKind = OperatorModifierKind;
#[derive(Clone, Debug, VariantArray)]
pub enum OperatorModifierKind {
    /// +
    Group, 
    /// .
    Float, 
    /// `
    Unsafe, 
    /// '
    Custom,
}

impl OpModKind {
    pub fn get_key(&self) -> &'static str {
        match self {
            Self::Group  => "+",
            Self::Float  => ".",
            Self::Unsafe => "`",
            Self::Custom => "'",
        }
    }

    pub fn to_mod(self) -> OpMod {
        match self {
            Self::Group  => OperatorModifier(OpMod::GROUP_MODIFIER_MASK),
            Self::Float  => OperatorModifier(OpMod::FLOAT_MODIFIER_MASK),
            Self::Unsafe => OperatorModifier(OpMod::UNSAFE_MODIFIER_MASK),
            Self::Custom => OperatorModifier(OpMod::CUSTOM_MODIFIER_MASK),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Assign {
    pub op: Option<BinOp>
}