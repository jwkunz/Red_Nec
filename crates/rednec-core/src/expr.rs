//! Parametric mathematical expression parser and dependency-resolving evaluator.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::error::CoreError;

/// Speed of light in vacuum (m/s).
pub const SPEED_OF_LIGHT: f64 = 299_792_458.0;

/// A value that may be a literal float or a symbolic mathematical expression.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ExprValue {
    Number(f64),
    Expr(String),
}

impl ExprValue {
    pub fn num(v: f64) -> Self {
        Self::Number(v)
    }

    pub fn expr(s: impl Into<String>) -> Self {
        Self::Expr(s.into())
    }

    pub fn eval(&self, env: &HashMap<String, f64>) -> Result<f64, CoreError> {
        match self {
            Self::Number(v) => Ok(*v),
            Self::Expr(s) => eval_expression(s, env),
        }
    }
}

impl From<f64> for ExprValue {
    fn from(v: f64) -> Self {
        Self::Number(v)
    }
}

impl From<&str> for ExprValue {
    fn from(s: &str) -> Self {
        Self::Expr(s.to_string())
    }
}

/// Evaluated parameter environment including built-in physics constants.
#[derive(Debug, Clone, Default)]
pub struct EvalContext {
    pub vars: HashMap<String, f64>,
}

impl EvalContext {
    /// Creates a context seeded with `pi`, `c`, `freq_mhz`, `freq`, and `lambda`/`wl`.
    pub fn with_frequency_mhz(freq_mhz: f64) -> Self {
        let mut vars = HashMap::new();
        vars.insert("pi".to_string(), std::f64::consts::PI);
        vars.insert("c".to_string(), SPEED_OF_LIGHT);
        if freq_mhz > 0.0 {
            let freq_hz = freq_mhz * 1e6;
            let wl = SPEED_OF_LIGHT / freq_hz;
            vars.insert("freq_mhz".to_string(), freq_mhz);
            vars.insert("freq".to_string(), freq_hz);
            vars.insert("lambda".to_string(), wl);
            vars.insert("wl".to_string(), wl);
        }
        Self { vars }
    }

    /// Evaluates a map of named symbolic parameters in topological dependency order.
    pub fn resolve_parameters(
        &mut self,
        params: &BTreeMap<String, ExprValue>,
    ) -> Result<(), CoreError> {
        let mut visiting = HashSet::new();
        let mut visited = HashSet::new();
        for name in params.keys() {
            self.resolve_one(name, params, &mut visiting, &mut visited)?;
        }
        Ok(())
    }

    fn resolve_one(
        &mut self,
        name: &str,
        params: &BTreeMap<String, ExprValue>,
        visiting: &mut HashSet<String>,
        visited: &mut HashSet<String>,
    ) -> Result<f64, CoreError> {
        if visited.contains(name) {
            return Ok(self.vars[name]);
        }
        if !visiting.insert(name.to_string()) {
            return Err(CoreError::CyclicParameter(name.to_string()));
        }
        let val = match params.get(name) {
            Some(ExprValue::Number(n)) => *n,
            Some(ExprValue::Expr(expr)) => {
                let tokens = tokenize(expr)?;
                let ast = Parser::new(&tokens).parse()?;
                let mut deps = Vec::new();
                ast.collect_identifiers(&mut deps);
                for dep in deps {
                    if params.contains_key(&dep) && !visited.contains(&dep) {
                        self.resolve_one(&dep, params, visiting, visited)?;
                    }
                }
                ast.eval(&self.vars)?
            }
            None => return Err(CoreError::UnknownParameter(name.to_string())),
        };
        visiting.remove(name);
        visited.insert(name.to_string());
        self.vars.insert(name.to_string(), val);
        Ok(val)
    }
}

/// Evaluates a single mathematical expression string against `vars`.
pub fn eval_expression(input: &str, vars: &HashMap<String, f64>) -> Result<f64, CoreError> {
    let tokens = tokenize(input)?;
    let ast = Parser::new(&tokens).parse()?;
    ast.eval(vars)
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
    Comma,
}

fn tokenize(input: &str) -> Result<Vec<Token>, CoreError> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        match ch {
            '+' => {
                tokens.push(Token::Plus);
                i += 1;
            }
            '-' => {
                tokens.push(Token::Minus);
                i += 1;
            }
            '*' => {
                tokens.push(Token::Star);
                i += 1;
            }
            '/' => {
                tokens.push(Token::Slash);
                i += 1;
            }
            '^' => {
                tokens.push(Token::Caret);
                i += 1;
            }
            '(' => {
                tokens.push(Token::LParen);
                i += 1;
            }
            ')' => {
                tokens.push(Token::RParen);
                i += 1;
            }
            ',' => {
                tokens.push(Token::Comma);
                i += 1;
            }
            c if c.is_ascii_digit() || c == '.' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    i += 1;
                }
                if i < chars.len() && (chars[i] == 'e' || chars[i] == 'E') {
                    i += 1;
                    if i < chars.len() && (chars[i] == '+' || chars[i] == '-') {
                        i += 1;
                    }
                    while i < chars.len() && chars[i].is_ascii_digit() {
                        i += 1;
                    }
                }
                let slice: String = chars[start..i].iter().collect();
                let num = slice
                    .parse::<f64>()
                    .map_err(|_| CoreError::ExprParse(format!("invalid number '{slice}'")))?;
                tokens.push(Token::Number(num));
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                let ident: String = chars[start..i].iter().collect();
                tokens.push(Token::Ident(ident));
            }
            other => {
                return Err(CoreError::ExprParse(format!(
                    "unexpected character '{other}'"
                )));
            }
        }
    }
    Ok(tokens)
}

#[derive(Debug, Clone)]
enum Expr {
    Num(f64),
    Var(String),
    Neg(Box<Expr>),
    BinOp {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
    Call {
        name: String,
        args: Vec<Expr>,
    },
}

#[derive(Debug, Clone, Copy)]
enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
}

impl Expr {
    fn collect_identifiers(&self, out: &mut Vec<String>) {
        match self {
            Self::Num(_) => {}
            Self::Var(name) => out.push(name.clone()),
            Self::Neg(inner) => inner.collect_identifiers(out),
            Self::BinOp { lhs, rhs, .. } => {
                lhs.collect_identifiers(out);
                rhs.collect_identifiers(out);
            }
            Self::Call { args, .. } => {
                for arg in args {
                    arg.collect_identifiers(out);
                }
            }
        }
    }

    fn eval(&self, vars: &HashMap<String, f64>) -> Result<f64, CoreError> {
        match self {
            Self::Num(v) => Ok(*v),
            Self::Var(name) => vars
                .get(name)
                .copied()
                .or_else(|| vars.get(&name.to_ascii_lowercase()).copied())
                .ok_or_else(|| CoreError::UnknownParameter(name.clone())),
            Self::Neg(inner) => Ok(-inner.eval(vars)?),
            Self::BinOp { op, lhs, rhs } => {
                let l = lhs.eval(vars)?;
                let r = rhs.eval(vars)?;
                let val = match op {
                    BinOp::Add => l + r,
                    BinOp::Sub => l - r,
                    BinOp::Mul => l * r,
                    BinOp::Div => {
                        if r == 0.0 {
                            return Err(CoreError::ExprEval("division by zero".to_string()));
                        }
                        l / r
                    }
                    BinOp::Pow => l.powf(r),
                };
                if !val.is_finite() {
                    return Err(CoreError::ExprEval("non-finite result".to_string()));
                }
                Ok(val)
            }
            Self::Call { name, args } => {
                let vals: Result<Vec<f64>, CoreError> = args.iter().map(|a| a.eval(vars)).collect();
                let vals = vals?;
                let lname = name.to_ascii_lowercase();
                let res = match (lname.as_str(), vals.as_slice()) {
                    ("sin", [x]) => x.sin(),
                    ("cos", [x]) => x.cos(),
                    ("tan", [x]) => x.tan(),
                    ("asin", [x]) => x.asin(),
                    ("acos", [x]) => x.acos(),
                    ("atan", [x]) => x.atan(),
                    ("atan2", [y, x]) => y.atan2(*x),
                    ("sqrt", [x]) => x.sqrt(),
                    ("abs", [x]) => x.abs(),
                    ("ln", [x]) => x.ln(),
                    ("log10", [x]) => x.log10(),
                    ("exp", [x]) => x.exp(),
                    ("deg", [x]) => x.to_degrees(),
                    ("rad", [x]) => x.to_radians(),
                    ("min", [a, b]) => a.min(*b),
                    ("max", [a, b]) => a.max(*b),
                    ("pow", [a, b]) => a.powf(*b),
                    _ => {
                        return Err(CoreError::ExprEval(format!(
                            "unknown function '{name}' with {} argument(s)",
                            vals.len()
                        )));
                    }
                };
                if !res.is_finite() {
                    return Err(CoreError::ExprEval(format!(
                        "non-finite result in '{name}'"
                    )));
                }
                Ok(res)
            }
        }
    }
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(tokens: &'a [Token]) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<&Token> {
        let tok = self.tokens.get(self.pos);
        if tok.is_some() {
            self.pos += 1;
        }
        tok
    }

    fn parse(&mut self) -> Result<Expr, CoreError> {
        if self.tokens.is_empty() {
            return Err(CoreError::ExprParse("empty expression".to_string()));
        }
        let expr = self.parse_add_sub()?;
        if let Some(tok) = self.peek() {
            return Err(CoreError::ExprParse(format!(
                "unexpected trailing token {tok:?}"
            )));
        }
        Ok(expr)
    }

    fn parse_add_sub(&mut self) -> Result<Expr, CoreError> {
        let mut lhs = self.parse_mul_div()?;
        while let Some(tok) = self.peek() {
            let op = match tok {
                Token::Plus => BinOp::Add,
                Token::Minus => BinOp::Sub,
                _ => break,
            };
            self.next();
            let rhs = self.parse_mul_div()?;
            lhs = Expr::BinOp {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_mul_div(&mut self) -> Result<Expr, CoreError> {
        let mut lhs = self.parse_power()?;
        while let Some(tok) = self.peek() {
            let op = match tok {
                Token::Star => BinOp::Mul,
                Token::Slash => BinOp::Div,
                _ => break,
            };
            self.next();
            let rhs = self.parse_power()?;
            lhs = Expr::BinOp {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_power(&mut self) -> Result<Expr, CoreError> {
        let lhs = self.parse_unary()?;
        if matches!(self.peek(), Some(Token::Caret)) {
            self.next();
            let rhs = self.parse_power()?;
            Ok(Expr::BinOp {
                op: BinOp::Pow,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            })
        } else {
            Ok(lhs)
        }
    }

    fn parse_unary(&mut self) -> Result<Expr, CoreError> {
        match self.peek() {
            Some(Token::Plus) => {
                self.next();
                self.parse_unary()
            }
            Some(Token::Minus) => {
                self.next();
                Ok(Expr::Neg(Box::new(self.parse_unary()?)))
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, CoreError> {
        match self.next().cloned() {
            Some(Token::Number(v)) => Ok(Expr::Num(v)),
            Some(Token::Ident(name)) => {
                if matches!(self.peek(), Some(Token::LParen)) {
                    self.next();
                    let mut args = Vec::new();
                    if !matches!(self.peek(), Some(Token::RParen)) {
                        loop {
                            args.push(self.parse_add_sub()?);
                            if matches!(self.peek(), Some(Token::Comma)) {
                                self.next();
                            } else {
                                break;
                            }
                        }
                    }
                    if !matches!(self.next(), Some(Token::RParen)) {
                        return Err(CoreError::ExprParse("missing closing ')'".to_string()));
                    }
                    Ok(Expr::Call { name, args })
                } else {
                    Ok(Expr::Var(name))
                }
            }
            Some(Token::LParen) => {
                let inner = self.parse_add_sub()?;
                if !matches!(self.next(), Some(Token::RParen)) {
                    return Err(CoreError::ExprParse("missing closing ')'".to_string()));
                }
                Ok(inner)
            }
            other => Err(CoreError::ExprParse(format!(
                "expected primary expression, found {other:?}"
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_arithmetic_and_functions() {
        let ctx = EvalContext::with_frequency_mhz(300.0);
        let val = eval_expression("lambda / 2.0 * cos(0) + sin(rad(30))", &ctx.vars).unwrap();
        let expected = (SPEED_OF_LIGHT / 300e6) / 2.0 + 0.5;
        assert!((val - expected).abs() < 1e-12);
    }

    #[test]
    fn resolves_parameter_dependencies() {
        let mut params = BTreeMap::new();
        params.insert("half_len".into(), ExprValue::expr("len / 2"));
        params.insert("len".into(), ExprValue::expr("0.475 * lambda"));

        let mut ctx = EvalContext::with_frequency_mhz(146.0);
        ctx.resolve_parameters(&params).unwrap();
        let len = ctx.vars["len"];
        let half = ctx.vars["half_len"];
        assert!((half * 2.0 - len).abs() < 1e-12);
    }

    #[test]
    fn detects_cyclic_parameters() {
        let mut params = BTreeMap::new();
        params.insert("a".into(), ExprValue::expr("b + 1"));
        params.insert("b".into(), ExprValue::expr("a + 1"));

        let mut ctx = EvalContext::with_frequency_mhz(100.0);
        let err = ctx.resolve_parameters(&params).unwrap_err();
        assert!(matches!(err, CoreError::CyclicParameter(_)));
    }
}
