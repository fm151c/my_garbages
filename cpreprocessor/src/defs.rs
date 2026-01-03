#[allow(dead_code)]
#[allow(non_camel_case_types)]
#[derive(Debug, Eq, PartialEq, Copy, Clone)]
pub enum PPDirective {
    IF, IFDEF, IFNDEF, ELIF, ELSE, ENDIF, INCLUDE, DEFINE, UNDEF, LINE, ERROR,
    PRAGMA, NON, DEFINED,
}
