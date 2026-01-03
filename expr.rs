/*
    let mut tokens: Vec<PPToken> = Vec::new();
    // tokens.push(PPToken::new(PPTokenType::LEFT_PAREN, None, None, 0));
    // tokens.push(PPToken::new(PPTokenType::MINUS, None, None, 0));
    // tokens.push(PPToken::new(PPTokenType::NUMBER, None, Some(Literal::new_int(5)), 0));
    // tokens.push(PPToken::new(PPTokenType::MINUS, None, None, 0));
    // tokens.push(PPToken::new(PPTokenType::NUMBER, None, Some(Literal::new_int(3)), 0));
    // tokens.push(PPToken::new(PPTokenType::RIGHT_PAREN, None, None, 0));
    // tokens.push(PPToken::new(PPTokenType::STAR, None, None, 0));
    // tokens.push(PPToken::new(PPTokenType::NUMBER, None, Some(Literal::new_int(2)), 0));
    // tokens.push(PPToken::new(PPTokenType::SLASH, None, None, 0));
    // tokens.push(PPToken::new(PPTokenType::NUMBER, None, Some(Literal::new_int(6)), 0));
    // tokens.push(PPToken::new(PPTokenType::PLUS, None, None, 0));
    // tokens.push(PPToken::new(PPTokenType::NUMBER, None, Some(Literal::new_int(9)), 0));
    // tokens.push(PPToken::new(PPTokenType::MINUS, None, None, 0));
    // tokens.push(PPToken::new(PPTokenType::NUMBER, None, Some(Literal::new_int(1)), 0));

    // NOTE: test conditional expression
    tokens.push(PPToken::new(PPTokenType::NUMBER, None, Some(Literal::new_int(3)), 0));
    tokens.push(PPToken::new(PPTokenType::MINUS, None, None, 0));
    tokens.push(PPToken::new(PPTokenType::NUMBER, None, Some(Literal::new_int(1)), 0));
    tokens.push(PPToken::new(PPTokenType::QUESTION, None, None, 0));
    tokens.push(PPToken::new(PPTokenType::NUMBER, None, Some(Literal::new_int(2)), 0));
    tokens.push(PPToken::new(PPTokenType::COLON, None, None, 0));
    tokens.push(PPToken::new(PPTokenType::NUMBER, None, Some(Literal::new_int(3)), 0));


    // multiplicative_expr
    // additive_expr
    let mut index = 0;
    let expr = expression(&mut tokens, &mut index);
    println!("--------------------------------------------------");
    println!("{}", expr.print());
    println!("{}", expr.eval());
*/

use crate::scanner::PPToken;
use crate::defs::PPTokenType;

// lower precedence to higher precedence

pub trait Expr {
    fn print(&self) -> String;
    fn eval(&self) -> i64;
}

pub struct BinaryExpr {
    left: Box<dyn Expr>,
    op: PPToken,
    right: Box<dyn Expr>,
}

pub struct GroupingExpr {
    expr: Box<dyn Expr>,
}

pub struct LiteralExpr {
    num: i64
}

pub struct UnaryExpr {
    op: PPToken,
    right: Box<dyn Expr>,
}

pub struct TripExpr {
    cond: Box<dyn Expr>,
    truthy: Box<dyn Expr>,
    falsey: Box<dyn Expr>,
}

// ------------------------------ Expr trait ---------------------------------
impl Expr for LiteralExpr {
    fn print(&self) -> String {
        format!("{}", self.num)
    }

    fn eval(&self) -> i64 {
        self.num
    }
}

impl Expr for GroupingExpr {
    fn print(&self) -> String {
        format!("(G {})", self.expr.print())
    }

    fn eval(&self) -> i64 {
        self.expr.eval()
    }
}


impl Expr for BinaryExpr {
    fn print(&self) -> String {
        format!("({} {} {})", self.op.ty, self.left.print(), self.right.print())
    }

    fn eval(&self) -> i64 {
        let l = self.left.eval();
        let r = self.right.eval();

        match self.op.ty {
            PPTokenType::STAR => l * r,
            PPTokenType::SLASH => l / r,
            PPTokenType::PERCENT => l % r,
            PPTokenType::PLUS => l + r,
            PPTokenType::MINUS => l - r,
            _ => todo!(),
        }
    }
}

impl Expr for UnaryExpr {
    fn print(&self) -> String {
        format!("({} {})", self.op.ty, self.right.print())
    }

    fn eval(&self) -> i64 {
        let r = self.right.eval();

        match self.op.ty {
            PPTokenType::MINUS => -r,
            PPTokenType::PLUS => r,
            PPTokenType::BANG => !r,
            _ => todo!(),
        }
    }
}

impl Expr for TripExpr {
    fn print(&self) -> String {
        format!("(T {} {} {})", self.cond.print(), self.truthy.print(), self.falsey.print())
    }

    fn eval(&self) -> i64 {
        let cond = self.cond.eval() != 0;

        if cond {
            self.truthy.eval()
        } else {
            self.falsey.eval()
        }
    }
}

// ------------------------------- impl --------------------------------------

impl LiteralExpr {
    fn number(token: &PPToken) -> Box<dyn Expr> {
        assert_eq!(token.ty, PPTokenType::NUMBER);

        Box::new(Self {
            num: unsafe { token.literal.as_ref().unwrap().val.si }
        })
    }
}

impl BinaryExpr {
    fn new(left: Box<dyn Expr>, op: PPToken, right: Box<dyn Expr>) -> Box<dyn Expr> {
        Box::new(Self { left, op, right })
    }
}

impl GroupingExpr {
    fn new(tokens: &Vec<PPToken>, idx: &mut usize) -> Box<dyn Expr> {
        let group;
        if *idx < tokens.len()
            && tokens[*idx].ty != PPTokenType::RIGHT_PAREN {
            group = Self { expr: expression(tokens, idx) };
        } else {
            todo!();
        }
        *idx += 1;

        Box::new(group)
    }
}

impl UnaryExpr {
    fn new(op: PPToken, right: Box<dyn Expr>) -> Box<dyn Expr> {
        Box::new(Self { op, right })
    }
}

impl TripExpr {
    fn new(cond: Box<dyn Expr>, truthy: Box<dyn Expr>, falsey: Box<dyn Expr>) -> Box<dyn Expr> {
        Box::new(Self { cond, truthy, falsey })
    }
}

fn primary_expr(tokens: &Vec<PPToken>, idx: &mut usize) -> Box<dyn Expr> {
    // bound check
    let token = &tokens[*idx];
    *idx += 1;

    if token.ty == PPTokenType::NUMBER {
        LiteralExpr::number(token)
    } else if token.ty == PPTokenType::LEFT_PAREN {
        GroupingExpr::new(tokens, idx)
    } else {
        unreachable!();
    }
}

fn unary_expr(tokens: &Vec<PPToken>, idx: &mut usize) -> Box<dyn Expr> {
    if *idx < tokens.len()
        && (tokens[*idx].ty == PPTokenType::MINUS
            || tokens[*idx].ty == PPTokenType::PLUS
            || tokens[*idx].ty == PPTokenType::BANG) {
        let token = tokens[*idx].clone();
        *idx += 1;
        UnaryExpr::new(token, unary_expr(tokens, idx))
    } else {
        primary_expr(tokens, idx)
    }
}

fn mutiplicative_expr(tokens: &Vec<PPToken>, idx: &mut usize) -> Box<dyn Expr> {
    let mut expr = unary_expr(tokens, idx);

    while *idx < tokens.len()
        && (tokens[*idx].ty == PPTokenType::STAR
            || tokens[*idx].ty == PPTokenType::SLASH
            || tokens[*idx].ty == PPTokenType::PERCENT) {
        let op = tokens[*idx].clone();
        *idx += 1;
        let right = unary_expr(tokens, idx);
        expr = BinaryExpr::new(expr, op, right);
    }

    expr
}

fn additive_expr(tokens: &Vec<PPToken>, idx: &mut usize) -> Box<dyn Expr> {
    let mut expr = mutiplicative_expr(tokens, idx);

    while *idx < tokens.len()
        && (tokens[*idx].ty == PPTokenType::PLUS
            || tokens[*idx].ty == PPTokenType::MINUS) {
        let op = tokens[*idx].clone();
        *idx += 1;
        let right = mutiplicative_expr(tokens, idx);
        expr = BinaryExpr::new(expr, op, right);
    }

    expr
}

fn conditional_expr(tokens: &Vec<PPToken>, idx: &mut usize) -> Box<dyn Expr> {
    let mut expr = additive_expr(tokens, idx);

    if *idx < tokens.len()
        && tokens[*idx].ty == PPTokenType::QUESTION {
        *idx += 1;
        let truthy = expression(tokens, idx);
        // expect `:`
        let falsey = if *idx < tokens.len()
            && tokens[*idx].ty == PPTokenType::COLON {
            *idx += 1;
            conditional_expr(tokens, idx)
        } else {
            todo!();
        };

        expr = TripExpr::new(expr, truthy, falsey);
    }

    expr
}

pub fn expression(tokens: &Vec<PPToken>, idx: &mut usize) -> Box<dyn Expr> {
    conditional_expr(tokens, idx)
}
