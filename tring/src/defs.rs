#[allow(dead_code)]
#[allow(non_camel_case_types)]
pub enum Token {
    // Preprocess Directives
    PP_if,
    PP_ifdef,
    PP_ifndef,
    PP_elif,
    PP_else,
    PP_endif,
    PP_include,
    PP_define,
    PP_undef,
    PP_line,
    PP_error,
    PP_pargma,
    PP_non,

    // Others
    T_Eof,
    T_Unknown,

    // Keyword
    // C99
    K_auto,
    K_break,
    K_case,
    K_char,
    K_const,
    K_continue,
    K_default,
    K_do,
    K_double,
    K_else,
    K_enum,
    K_extern,
    K_float,
    K_for,
    K_goto,
    K_if,
    K_inline,
    K_int,
    K_long,
    K_register,
    K_restrict,
    K_return,
    K_short,
    K_signed,
    K_sizeof,
    K_static,
    K_struct,
    K_switch,
    K_typedef,
    K_union,
    K_unsigned,
    K_void,
    K_volatile,
    K_while,
    K__Bool,
    K__Complex,
    K__Imaginary,
    // C11
    K__Alignas,
    K__Alignof,
    K__Atomic,
    K__Generic,
    K__Noreturn,
    K__Static_assert,
    K__Thread_local,
    // C17
    K__Decimal128,
    K__Decimal32,
    K__Decimal64,
    // C23 seems making c more complicated than ever, holy shit
    // TODO:
}

// pub enum PPTokenKind {
//     HeaderName,
//     Identifier,
//     PPNumber,
//     CharacterConstant,
//     StringLiteral,
//     Punctuator,
//     NonWhiteSpaceChar,
// }

// const list
pub const G_PP_STR2TOKEN: [(&'static str, Token); 13] = [
    ("if", Token::PP_if),
    ("ifdef", Token::PP_ifdef),
    ("ifndef", Token::PP_ifndef),
    ("elif", Token::PP_elif),
    ("else", Token::PP_else),
    ("endif", Token::PP_endif),
    ("include", Token::PP_include),
    ("define", Token::PP_define),
    ("undef", Token::PP_undef),
    ("line", Token::PP_line),
    ("error", Token::PP_error),
    ("pargma", Token::PP_pargma),
    ("non", Token::PP_non),
];
