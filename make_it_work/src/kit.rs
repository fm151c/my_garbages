pub fn is_alpha(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_'
}

pub fn is_digit(c: u8) -> bool {
    c.is_ascii_digit()
}

pub fn is_alpha_numeric(c: u8) -> bool {
    is_alpha(c) || is_digit(c)
}

pub fn is_white_space_no_new_line(c: u8) -> bool {
    c.is_ascii_whitespace() && c != b'\n'
}
