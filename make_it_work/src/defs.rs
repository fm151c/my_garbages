#[allow(dead_code)]
#[allow(non_camel_case_types)]
#[derive(Debug, Eq, PartialEq, Copy, Clone)]
pub enum PPTokenType {
    // keywords
    IF, IFDEF, IFNDEF, ELIF, ELSE, ENDIF, INCLUDE, DEFINE, UNDEF, LINE, ERROR,
    PRAGMA, NON, DEFINED,

    // NOTE: <: :> <% %> %: %:%: are not supported

    // TODO: some of these operator are not available for preprocessing
    // single character tokens
    COMMA, // ,
    COLON, // :
    SEMICOLON, // ;
    TILDE, // ~
    QUESTION, // ?
    LEFT_PAREN, RIGHT_PAREN,   // ()
    LEFT_BRACKET, RIGHT_BRACKET,  // []
    LEFT_BRACE, RIGHT_BRACE,  // {}
    // one or more character tokens
    DOT, DOT_DOT_DOT,  // . ...
    BANG, BANG_EQUAL, // ! !=
    EQUAL, EQUAL_EQUAL, // = ==
    SLASH, SLASH_EQUAL, // / /=
    STAR, STAR_EQUAL, // * *=
    CARET, CARET_EQUAL, // ^ ^=
    PERCENT, PERCENT_EQUAL, // % %=
    HASH, HASH_HASH,  // # ##
    PLUS, PLUS_PLUS, PLUS_EQUAL,  // + ++ +=
    AND, AND_AND, AND_EQUAL, // & && &=
    OR, OR_OR, OR_EQUAL, // | || |=
    MINUS, MINUS_MINUS, MINUS_EQUAL, MINUS_GREATER,  // - -- -= ->
    LESS, LESS_LESS, LESS_EQUAL, LESS_LESS_EQUAL, // < << <= <<=
    GREATER, GREATER_GREATER, GREATER_EQUAL, GREATER_GREATER_EQUAL, // > >> >= >>=

    // literals
    HEADER_NAME, IDENTIFIER, STRING, NUMBER, CHAR_CONST,

    EOF,
}

impl std::fmt::Display for PPTokenType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let op: &'static str = match *self {
            Self::COMMA => ",",
            Self::COLON => ":",
            Self::SEMICOLON => ";",
            Self::TILDE => "~",
            Self::QUESTION => "?",
            Self::LEFT_PAREN => "(",
            Self::RIGHT_PAREN => ")",
            Self::LEFT_BRACKET => "[",
            Self::RIGHT_BRACKET => "]",
            Self::LEFT_BRACE => "{",
            Self::RIGHT_BRACE => "}",
            Self::DOT => ".",
            Self::DOT_DOT_DOT => "...",
            Self::BANG => "!",
            Self::BANG_EQUAL => "!=",
            Self::EQUAL => "=",
            Self::EQUAL_EQUAL => "==",
            Self::SLASH => "/",
            Self::SLASH_EQUAL => "/=",
            Self::STAR => "*",
            Self::STAR_EQUAL => "*=",
            Self::CARET => "^",
            Self::CARET_EQUAL => "^=",
            Self::PERCENT => "%",
            Self::PERCENT_EQUAL => "%=",
            Self::HASH => "#",
            Self::HASH_HASH => "##",
            Self::PLUS => "+",
            Self::PLUS_PLUS => "++",
            Self::PLUS_EQUAL => "+=",
            Self::AND => "&",
            Self::AND_AND => "&&",
            Self::AND_EQUAL => "&=",
            Self::OR => "|",
            Self::OR_OR => "||",
            Self::OR_EQUAL => "|=",
            Self::MINUS => "-",
            Self::MINUS_MINUS => "--",
            Self::MINUS_EQUAL => "-=",
            Self::MINUS_GREATER => "->",
            Self::LESS => "<",
            Self::LESS_LESS => "<<",
            Self::LESS_EQUAL => "<=",
            Self::LESS_LESS_EQUAL => "<<=",
            Self::GREATER => ">",
            Self::GREATER_GREATER => ">>",
            Self::GREATER_EQUAL => ">=",
            Self::GREATER_GREATER_EQUAL => ">>=",
            _ => unreachable!(),
        };
        write!(f, "{}", op)
    }
}
