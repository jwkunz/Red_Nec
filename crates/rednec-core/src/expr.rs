//! Parametric mathematical expression parser, typed variables (Constant, Parameter, Equation),
//! and dependency-resolving evaluator with JavaScript expression semantics.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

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

/// Discriminated variable variant: immutable Constant, ranged/lockable Parameter, or JS Equation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum VariableKind {
    /// Fixed scalar constant.
    Constant { value: f64 },
    /// Adjustable parameter over `[min, max]` that can be locked/unlocked for sweeps & optimization.
    Parameter {
        value: f64,
        min: f64,
        max: f64,
        #[serde(default)]
        locked: bool,
    },
    /// Derived variable defined by a JavaScript-semantic expression string.
    Equation { expr: String },
}

/// Typed project variable with optional engineering units and description.
#[derive(Debug, Clone, PartialEq)]
pub struct Variable {
    pub kind: VariableKind,
    pub units: Option<String>,
    pub description: Option<String>,
}

#[derive(Serialize)]
struct VariableOut<'a> {
    #[serde(flatten)]
    kind: &'a VariableKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    units: &'a Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: &'a Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum VariableIn {
    Typed {
        #[serde(flatten)]
        kind: VariableKind,
        #[serde(default)]
        units: Option<String>,
        #[serde(default)]
        description: Option<String>,
    },
    LegacyNumber(f64),
    LegacyExpr(String),
}

impl Serialize for Variable {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        VariableOut {
            kind: &self.kind,
            units: &self.units,
            description: &self.description,
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Variable {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match VariableIn::deserialize(deserializer)? {
            VariableIn::Typed {
                kind,
                units,
                description,
            } => Ok(Self {
                kind,
                units,
                description,
            }),
            VariableIn::LegacyNumber(value) => Ok(Self::constant(value, None, None)),
            VariableIn::LegacyExpr(expr) => Ok(Self::equation(expr, None, None)),
        }
    }
}

impl Variable {
    pub fn constant(value: f64, units: Option<&str>, description: Option<&str>) -> Self {
        Self {
            kind: VariableKind::Constant { value },
            units: units.map(str::to_string),
            description: description.map(str::to_string),
        }
    }

    pub fn parameter(
        value: f64,
        min: f64,
        max: f64,
        locked: bool,
        units: Option<&str>,
        description: Option<&str>,
    ) -> Self {
        let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
        Self {
            kind: VariableKind::Parameter {
                value: value.clamp(lo, hi),
                min: lo,
                max: hi,
                locked,
            },
            units: units.map(str::to_string),
            description: description.map(str::to_string),
        }
    }

    pub fn equation(
        expr: impl Into<String>,
        units: Option<&str>,
        description: Option<&str>,
    ) -> Self {
        Self {
            kind: VariableKind::Equation { expr: expr.into() },
            units: units.map(str::to_string),
            description: description.map(str::to_string),
        }
    }

    /// Returns `Some((value, min, max))` if this variable is an unlocked `Parameter`.
    pub fn as_unlocked_parameter(&self) -> Option<(f64, f64, f64)> {
        match self.kind {
            VariableKind::Parameter {
                value,
                min,
                max,
                locked: false,
            } => Some((value, min, max)),
            _ => None,
        }
    }

    pub fn is_unlocked_parameter(&self) -> bool {
        self.as_unlocked_parameter().is_some()
    }

    /// Updates the numeric value of a `Parameter` (clamped to `[min, max]`) or `Constant`.
    pub fn set_numeric_value(&mut self, v: f64) {
        match &mut self.kind {
            VariableKind::Parameter {
                value, min, max, ..
            } => {
                *value = v.clamp(*min, *max);
            }
            VariableKind::Constant { value } => {
                *value = v;
            }
            VariableKind::Equation { .. } => {
                self.kind = VariableKind::Constant { value: v };
            }
        }
    }

    /// Formats the variable as a NEC `SY` expression string.
    pub fn to_sy_expr(&self) -> String {
        match &self.kind {
            VariableKind::Constant { value } | VariableKind::Parameter { value, .. } => {
                if *value == 0.0 {
                    "0".to_string()
                } else {
                    format!("{value}")
                }
            }
            VariableKind::Equation { expr } => expr.clone(),
        }
    }
}

impl From<ExprValue> for Variable {
    fn from(v: ExprValue) -> Self {
        match v {
            ExprValue::Number(n) => Self::constant(n, None, None),
            ExprValue::Expr(s) => Self::equation(s, None, None),
        }
    }
}

impl From<f64> for Variable {
    fn from(v: f64) -> Self {
        Self::constant(v, None, None)
    }
}

/// Evaluated parameter environment including built-in physics and JavaScript `Math` constants.
#[derive(Debug, Clone, Default)]
pub struct EvalContext {
    pub vars: HashMap<String, f64>,
}

impl EvalContext {
    /// Creates a context seeded with `pi`, `Math.PI`, `Math.E`, `Math.SQRT2`, `c`, `freq_mhz`, `freq`, and `lambda`/`wl`.
    pub fn with_frequency_mhz(freq_mhz: f64) -> Self {
        let mut vars = HashMap::new();
        vars.insert("pi".to_string(), std::f64::consts::PI);
        vars.insert("Math.PI".to_string(), std::f64::consts::PI);
        vars.insert("Math.E".to_string(), std::f64::consts::E);
        vars.insert("Math.SQRT2".to_string(), std::f64::consts::SQRT_2);
        vars.insert("Math.SQRT1_2".to_string(), std::f64::consts::FRAC_1_SQRT_2);
        vars.insert("Math.LN2".to_string(), std::f64::consts::LN_2);
        vars.insert("Math.LN10".to_string(), std::f64::consts::LN_10);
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

    /// Evaluates a map of typed [`Variable`] definitions in topological dependency order.
    pub fn resolve_variables(
        &mut self,
        params: &BTreeMap<String, Variable>,
    ) -> Result<(), CoreError> {
        let mut visiting = HashSet::new();
        let mut visited = HashSet::new();
        for name in params.keys() {
            self.resolve_one_var(name, params, &mut visiting, &mut visited)?;
        }
        Ok(())
    }

    /// Backward-compatible helper resolving legacy `ExprValue` parameter maps.
    pub fn resolve_parameters(
        &mut self,
        params: &BTreeMap<String, ExprValue>,
    ) -> Result<(), CoreError> {
        let converted: BTreeMap<String, Variable> = params
            .iter()
            .map(|(k, v)| (k.clone(), Variable::from(v.clone())))
            .collect();
        self.resolve_variables(&converted)
    }

    fn resolve_one_var(
        &mut self,
        name: &str,
        params: &BTreeMap<String, Variable>,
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
            Some(var) => match &var.kind {
                VariableKind::Constant { value } => *value,
                VariableKind::Parameter {
                    value, min, max, ..
                } => value.clamp(*min, *max),
                VariableKind::Equation { expr } => {
                    let tokens = tokenize(expr)?;
                    let ast = Parser::new(&tokens).parse()?;
                    let mut deps = Vec::new();
                    ast.collect_identifiers(&mut deps);
                    for dep in deps {
                        if params.contains_key(&dep) && !visited.contains(&dep) {
                            self.resolve_one_var(&dep, params, visiting, visited)?;
                        }
                    }
                    ast.eval(&self.vars)?
                }
            },
            None => return Err(CoreError::UnknownParameter(name.to_string())),
        };
        visiting.remove(name);
        visited.insert(name.to_string());
        self.vars.insert(name.to_string(), val);
        Ok(val)
    }
}

/// Evaluates a single JavaScript-semantic mathematical expression string against `vars`.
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
    StarStar,
    Slash,
    Percent,
    Caret,
    LParen,
    RParen,
    Comma,
    Question,
    Colon,
    Lt,
    Le,
    Gt,
    Ge,
    EqEq,
    Ne,
    AndAnd,
    OrOr,
    Bang,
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
                if i + 1 < chars.len() && chars[i + 1] == '*' {
                    tokens.push(Token::StarStar);
                    i += 2;
                } else {
                    tokens.push(Token::Star);
                    i += 1;
                }
            }
            '/' => {
                tokens.push(Token::Slash);
                i += 1;
            }
            '%' => {
                tokens.push(Token::Percent);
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
            '?' => {
                tokens.push(Token::Question);
                i += 1;
            }
            ':' => {
                tokens.push(Token::Colon);
                i += 1;
            }
            '<' => {
                if i + 1 < chars.len() && chars[i + 1] == '=' {
                    tokens.push(Token::Le);
                    i += 2;
                } else {
                    tokens.push(Token::Lt);
                    i += 1;
                }
            }
            '>' => {
                if i + 1 < chars.len() && chars[i + 1] == '=' {
                    tokens.push(Token::Ge);
                    i += 2;
                } else {
                    tokens.push(Token::Gt);
                    i += 1;
                }
            }
            '=' if i + 1 < chars.len() && chars[i + 1] == '=' => {
                if i + 2 < chars.len() && chars[i + 2] == '=' {
                    i += 3;
                } else {
                    i += 2;
                }
                tokens.push(Token::EqEq);
            }
            '!' => {
                if i + 1 < chars.len() && chars[i + 1] == '=' {
                    if i + 2 < chars.len() && chars[i + 2] == '=' {
                        i += 3;
                    } else {
                        i += 2;
                    }
                    tokens.push(Token::Ne);
                } else {
                    tokens.push(Token::Bang);
                    i += 1;
                }
            }
            '&' if i + 1 < chars.len() && chars[i + 1] == '&' => {
                tokens.push(Token::AndAnd);
                i += 2;
            }
            '|' if i + 1 < chars.len() && chars[i + 1] == '|' => {
                tokens.push(Token::OrOr);
                i += 2;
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
                while i < chars.len()
                    && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '.')
                {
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
    Not(Box<Expr>),
    BinOp {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
    Ternary {
        cond: Box<Expr>,
        then_expr: Box<Expr>,
        else_expr: Box<Expr>,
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
    Mod,
    Pow,
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
    And,
    Or,
}

impl Expr {
    fn collect_identifiers(&self, out: &mut Vec<String>) {
        match self {
            Self::Num(_) => {}
            Self::Var(name) => out.push(name.clone()),
            Self::Neg(inner) | Self::Not(inner) => inner.collect_identifiers(out),
            Self::BinOp { lhs, rhs, .. } => {
                lhs.collect_identifiers(out);
                rhs.collect_identifiers(out);
            }
            Self::Ternary {
                cond,
                then_expr,
                else_expr,
            } => {
                cond.collect_identifiers(out);
                then_expr.collect_identifiers(out);
                else_expr.collect_identifiers(out);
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
            Self::Var(name) => {
                if let Some(v) = vars.get(name).copied() {
                    return Ok(v);
                }
                match name.as_str() {
                    "Math.PI" | "PI" => return Ok(std::f64::consts::PI),
                    "Math.E" => return Ok(std::f64::consts::E),
                    "Math.SQRT2" => return Ok(std::f64::consts::SQRT_2),
                    "Math.SQRT1_2" => return Ok(std::f64::consts::FRAC_1_SQRT_2),
                    "Math.LN2" => return Ok(std::f64::consts::LN_2),
                    "Math.LN10" => return Ok(std::f64::consts::LN_10),
                    _ => {}
                }
                vars.get(&name.to_ascii_lowercase())
                    .copied()
                    .ok_or_else(|| CoreError::UnknownParameter(name.clone()))
            }
            Self::Neg(inner) => Ok(-inner.eval(vars)?),
            Self::Not(inner) => Ok(if inner.eval(vars)? == 0.0 { 1.0 } else { 0.0 }),
            Self::Ternary {
                cond,
                then_expr,
                else_expr,
            } => {
                if cond.eval(vars)? != 0.0 {
                    then_expr.eval(vars)
                } else {
                    else_expr.eval(vars)
                }
            }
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
                    BinOp::Mod => {
                        if r == 0.0 {
                            return Err(CoreError::ExprEval("modulo by zero".to_string()));
                        }
                        l % r
                    }
                    BinOp::Pow => l.powf(r),
                    BinOp::Lt => f64::from(l < r),
                    BinOp::Le => f64::from(l <= r),
                    BinOp::Gt => f64::from(l > r),
                    BinOp::Ge => f64::from(l >= r),
                    BinOp::Eq => f64::from((l - r).abs() < 1e-12),
                    BinOp::Ne => f64::from((l - r).abs() >= 1e-12),
                    BinOp::And => f64::from(l != 0.0 && r != 0.0),
                    BinOp::Or => f64::from(l != 0.0 || r != 0.0),
                };
                if !val.is_finite() {
                    return Err(CoreError::ExprEval("non-finite result".to_string()));
                }
                Ok(val)
            }
            Self::Call { name, args } => {
                let vals: Result<Vec<f64>, CoreError> = args.iter().map(|a| a.eval(vars)).collect();
                let vals = vals?;
                let stripped = name.strip_prefix("Math.").unwrap_or(name.as_str());
                let lname = stripped.to_ascii_lowercase();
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
                    ("ln" | "log", [x]) => x.ln(),
                    ("log10", [x]) => x.log10(),
                    ("log2", [x]) => x.log2(),
                    ("exp", [x]) => x.exp(),
                    ("floor", [x]) => x.floor(),
                    ("ceil", [x]) => x.ceil(),
                    ("round", [x]) => x.round(),
                    ("trunc", [x]) => x.trunc(),
                    ("sign", [x]) => {
                        if *x > 0.0 {
                            1.0
                        } else if *x < 0.0 {
                            -1.0
                        } else {
                            0.0
                        }
                    }
                    ("deg", [x]) => x.to_degrees(),
                    ("rad", [x]) => x.to_radians(),
                    ("min", xs) if !xs.is_empty() => {
                        xs.iter().copied().fold(f64::INFINITY, f64::min)
                    }
                    ("max", xs) if !xs.is_empty() => {
                        xs.iter().copied().fold(f64::NEG_INFINITY, f64::max)
                    }
                    ("pow", [a, b]) => a.powf(*b),
                    ("hypot", [a, b]) => a.hypot(*b),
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
        let expr = self.parse_ternary()?;
        if let Some(tok) = self.peek() {
            return Err(CoreError::ExprParse(format!(
                "unexpected trailing token {tok:?}"
            )));
        }
        Ok(expr)
    }

    fn parse_ternary(&mut self) -> Result<Expr, CoreError> {
        let cond = self.parse_or()?;
        if matches!(self.peek(), Some(Token::Question)) {
            self.next();
            let then_expr = self.parse_ternary()?;
            if !matches!(self.next(), Some(Token::Colon)) {
                return Err(CoreError::ExprParse(
                    "expected ':' in ternary expression".to_string(),
                ));
            }
            let else_expr = self.parse_ternary()?;
            Ok(Expr::Ternary {
                cond: Box::new(cond),
                then_expr: Box::new(then_expr),
                else_expr: Box::new(else_expr),
            })
        } else {
            Ok(cond)
        }
    }

    fn parse_or(&mut self) -> Result<Expr, CoreError> {
        let mut lhs = self.parse_and()?;
        while matches!(self.peek(), Some(Token::OrOr)) {
            self.next();
            let rhs = self.parse_and()?;
            lhs = Expr::BinOp {
                op: BinOp::Or,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_and(&mut self) -> Result<Expr, CoreError> {
        let mut lhs = self.parse_comparison()?;
        while matches!(self.peek(), Some(Token::AndAnd)) {
            self.next();
            let rhs = self.parse_comparison()?;
            lhs = Expr::BinOp {
                op: BinOp::And,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_comparison(&mut self) -> Result<Expr, CoreError> {
        let mut lhs = self.parse_add_sub()?;
        while let Some(tok) = self.peek() {
            let op = match tok {
                Token::Lt => BinOp::Lt,
                Token::Le => BinOp::Le,
                Token::Gt => BinOp::Gt,
                Token::Ge => BinOp::Ge,
                Token::EqEq => BinOp::Eq,
                Token::Ne => BinOp::Ne,
                _ => break,
            };
            self.next();
            let rhs = self.parse_add_sub()?;
            lhs = Expr::BinOp {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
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
                Token::Percent => BinOp::Mod,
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
        if matches!(self.peek(), Some(Token::Caret | Token::StarStar)) {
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
            Some(Token::Bang) => {
                self.next();
                Ok(Expr::Not(Box::new(self.parse_unary()?)))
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
                            args.push(self.parse_ternary()?);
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
                let inner = self.parse_ternary()?;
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
    fn evaluates_javascript_math_and_ternary_semantics() {
        let ctx = EvalContext::with_frequency_mhz(300.0);
        let val = eval_expression(
            "Math.sqrt(3) / 2 * (2 ** 3) + (freq_mhz > 200 ? Math.PI : 0)",
            &ctx.vars,
        )
        .unwrap();
        let expected = 3.0_f64.sqrt() / 2.0 * 8.0 + std::f64::consts::PI;
        assert!((val - expected).abs() < 1e-12);
    }

    #[test]
    fn resolves_typed_variables_and_legacy_json() {
        let mut vars = BTreeMap::new();
        vars.insert(
            "scale".into(),
            Variable::parameter(
                0.475,
                0.4,
                0.55,
                false,
                Some("lambda"),
                Some("Dipole length"),
            ),
        );
        vars.insert(
            "wire_rad".into(),
            Variable::constant(0.001, Some("m"), Some("Conductor radius")),
        );
        vars.insert(
            "half_len".into(),
            Variable::equation("scale * lambda / 2", Some("m"), Some("Half element length")),
        );

        let mut ctx = EvalContext::with_frequency_mhz(146.0);
        ctx.resolve_variables(&vars).unwrap();
        let expected = 0.475 * (SPEED_OF_LIGHT / 146e6) / 2.0;
        assert!((ctx.vars["half_len"] - expected).abs() < 1e-12);
        assert!(vars["scale"].is_unlocked_parameter());
        assert!(!vars["wire_rad"].is_unlocked_parameter());

        // Legacy JSON deserialization compatibility
        let legacy: Variable = serde_json::from_str("\"0.25 * lambda\"").unwrap();
        assert!(matches!(legacy.kind, VariableKind::Equation { .. }));
        let legacy_num: Variable = serde_json::from_str("0.002").unwrap();
        assert!(matches!(legacy_num.kind, VariableKind::Constant { .. }));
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
