pub mod advanced;

use std::collections::HashMap;


#[derive(Clone, Debug, PartialEq)]
enum Token {
    Id(String), Num(i64), Str(String),
    Plus, Minus, Star, Slash, Eq, EqEq, Ne, Lt, Gt,
    Le, Ge, LParen, RParen, Comma, Colon, Arrow,
    Amp, Dot, Newline, Indent, Dedent,
    LBrace, RBrace, LBracket, RBracket, Semi,
}

fn lex(src: &str) -> Result<Vec<Token>, String> {
    let mut out = Vec::new();
    let mut indents = vec![0usize];

    for (line_no, line) in src.lines().enumerate() {
        if line.contains('\t') {
            return Err(format!("Line {}: TAB is forbidden; use 4 spaces", line_no + 1));
        }

        let trimmed = line.trim_start();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        let indent = line.len() - trimmed.len();
        if indent % 4 != 0 {
            return Err(format!("Line {}: indentation must use multiples of 4 spaces", line_no + 1));
        }

        let current = *indents.last().unwrap();

        if indent > current {
            if indent != current + 4 {
                return Err(format!("Line {}: indentation may increase by only 4 spaces", line_no + 1));
            }
            indents.push(indent);
            out.push(Token::Indent);
        } else if indent < current {
            while indent < *indents.last().unwrap() {
                indents.pop();
                out.push(Token::Dedent);
            }
            if indent != *indents.last().unwrap() {
                return Err(format!("Line {}: inconsistent indentation", line_no + 1));
            }
        }

        let mut chars = trimmed.chars().peekable();

        while let Some(c) = chars.next() {
            match c {
                ' ' | '\r' => {}
                '#' => break,
                '0'..='9' => {
                    let mut n = c.to_string();
                    while chars.peek().is_some_and(|x| x.is_ascii_digit()) {
                        n.push(chars.next().unwrap());
                    }
                    out.push(Token::Num(n.parse().map_err(|_| "Integer overflow")?));
                }
                '"' => {
                    let mut value = String::new();
                    loop {
                        match chars.next() {
                            Some('"') => break,
                            Some('\\') => match chars.next() {
                                Some('n') => value.push('\n'),
                                Some('t') => value.push('\t'),
                                Some('"') => value.push('"'),
                                Some('\\') => value.push('\\'),
                                Some(c) => return Err(format!("Invalid escape: \\{c}")),
                                None => return Err("Unterminated escape".into()),
                            },
                            Some(c) => value.push(c),
                            None => return Err(format!("Line {}: unterminated string", line_no + 1)),
                        }
                    }
                    out.push(Token::Str(value));
                }
                'a'..='z' | 'A'..='Z' | '_' => {
                    let mut name = c.to_string();
                    while chars.peek().is_some_and(|x| x.is_ascii_alphanumeric() || *x == '_') {
                        name.push(chars.next().unwrap());
                    }
                    out.push(Token::Id(name));
                }
                '+' => out.push(Token::Plus),
                '-' => {
                    if chars.peek() == Some(&'>') {
                        chars.next();
                        out.push(Token::Arrow);
                    } else {
                        out.push(Token::Minus);
                    }
                }
                '*' => out.push(Token::Star),
                '/' => out.push(Token::Slash),
                '&' => out.push(Token::Amp),
                '.' => out.push(Token::Dot),
                '{' => out.push(Token::LBrace),
                '}' => out.push(Token::RBrace),
                '[' => out.push(Token::LBracket),
                ']' => out.push(Token::RBracket),
                ';' => out.push(Token::Semi),
                '(' => out.push(Token::LParen),
                ')' => out.push(Token::RParen),
                ',' => out.push(Token::Comma),
                ':' => out.push(Token::Colon),
                '=' => {
                    if chars.peek() == Some(&'=') {
                        chars.next();
                        out.push(Token::EqEq);
                    } else {
                        out.push(Token::Eq);
                    }
                }
                '!' => {
                    if chars.peek() == Some(&'=') {
                        chars.next();
                        out.push(Token::Ne);
                    } else {
                        return Err(format!("Line {}: unexpected !", line_no + 1));
                    }
                }
                '<' => {
                    if chars.peek() == Some(&'=') {
                        chars.next();
                        out.push(Token::Le);
                    } else {
                        out.push(Token::Lt);
                    }
                }
                '>' => {
                    if chars.peek() == Some(&'=') {
                        chars.next();
                        out.push(Token::Ge);
                    } else {
                        out.push(Token::Gt);
                    }
                }
                _ => return Err(format!("Line {}: unexpected character {c}", line_no + 1)),
            }
        }

        out.push(Token::Newline);
    }

    while indents.len() > 1 {
        indents.pop();
        out.push(Token::Dedent);
    }

    Ok(out)
}


#[derive(Clone, Debug, PartialEq)]
enum Type {
    I64,
    I32,
    U64,
    F64,
    Bool,
    Str,
    Unit,
    Pointer(Box<Type>),
    Reference(Box<Type>),
    Named(String),
    Generic(String, Vec<Type>),
}

#[derive(Clone, Debug)]
struct StructField {
    name: String,
    ty: Type,
}

#[derive(Clone, Debug)]
struct StructDecl {
    name: String,
    generics: Vec<String>,
    fields: Vec<StructField>,
}

#[derive(Clone, Debug)]
struct EnumVariant {
    name: String,
    fields: Vec<Type>,
}

#[derive(Clone, Debug)]
struct EnumDecl {
    name: String,
    generics: Vec<String>,
    variants: Vec<EnumVariant>,
}

#[derive(Clone, Debug)]
enum ModuleDecl {
    Import(String),
    Export(String),
}

#[derive(Clone)]
enum Expr {
    Int(i64), Str(String), Var(String),
    Bin(Box<Expr>, String, Box<Expr>),
    Call(String, Vec<Expr>),
}

#[derive(Clone)]
enum Stmt {
    Print(Expr), Let(String, Expr), Assign(String, Expr),
    Ret(Expr), If(Expr, Vec<Stmt>, Vec<Stmt>),
    Loop(Expr, Vec<Stmt>), While(Expr, Vec<Stmt>),
    Break, Continue, Expr(Expr),
}

struct Function {
    name: String,
    params: Vec<String>,
    body: Vec<Stmt>,
}

struct Parser {
    t: Vec<Token>,
    p: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> { self.t.get(self.p) }
    fn take(&mut self) -> Option<Token> {
        let x = self.t.get(self.p).cloned();
        self.p += usize::from(x.is_some());
        x
    }
    fn skip(&mut self) {
        while self.peek() == Some(&Token::Newline) { self.take(); }
    }
    fn word(&mut self, w: &str) -> bool {
        if self.peek() == Some(&Token::Id(w.into())) {
            self.take(); true
        } else { false }
    }
    fn expect(&mut self, t: Token) -> Result<(), String> {
        if self.take() == Some(t.clone()) { Ok(()) }
        else { Err(format!("Expected {t:?}")) }
    }
    fn expression(&mut self, min: u8) -> Result<Expr, String> {
        let mut left = match self.take() {
            Some(Token::Num(n)) => Expr::Int(n),
            Some(Token::Str(s)) => Expr::Str(s),
            Some(Token::Id(n)) => {
                if self.peek() == Some(&Token::LParen) {
                    self.take();
                    let mut args = Vec::new();
                    if self.peek() != Some(&Token::RParen) {
                        loop {
                            args.push(self.expression(0)?);
                            if self.peek() != Some(&Token::Comma) { break; }
                            self.take();
                        }
                    }
                    self.expect(Token::RParen)?;
                    Expr::Call(n, args)
                } else { Expr::Var(n) }
            }
            Some(Token::LParen) => {
                let e = self.expression(0)?;
                self.expect(Token::RParen)?;
                e
            }
            Some(Token::Minus) => Expr::Bin(
                Box::new(Expr::Int(0)), "-".into(), Box::new(self.expression(7)?)
            ),
            x => return Err(format!("Expected expression, got {x:?}")),
        };

        loop {
            let (op, prec) = match self.peek() {
                Some(Token::EqEq) => ("==", 1),
                Some(Token::Ne) => ("!=", 1),
                Some(Token::Lt) => ("<", 1),
                Some(Token::Gt) => (">", 1),
                Some(Token::Le) => ("<=", 1),
                Some(Token::Ge) => (">=", 1),
                Some(Token::Plus) => ("+", 3),
                Some(Token::Minus) => ("-", 3),
                Some(Token::Star) => ("*", 5),
                Some(Token::Slash) => ("/", 5),
                _ => break,
            };
            if prec < min { break; }
            self.take();
            let right = self.expression(prec + 1)?;
            left = Expr::Bin(Box::new(left), op.into(), Box::new(right));
        }
        Ok(left)
    }

    fn block(&mut self, stops: &[&str]) -> Result<Vec<Stmt>, String> {
        let mut body = Vec::new();
        loop {
            self.skip();
            if self.peek().is_none() { break; }
            if let Some(Token::Id(w)) = self.peek() {
                if stops.contains(&w.as_str()) { break; }
            }

            if self.word("prnt") {
                self.expect(Token::LParen)?;
                let e = self.expression(0)?;
                self.expect(Token::RParen)?;
                body.push(Stmt::Print(e));
            } else if self.word("let") || self.word("cons") {
                let name = match self.take() {
                    Some(Token::Id(n)) => n,
                    _ => return Err("Expected variable name".into()),
                };
                if self.peek() == Some(&Token::Colon) {
                    self.take();
                    self.take();
                }
                self.expect(Token::Eq)?;
                body.push(Stmt::Let(name, self.expression(0)?));
            } else if self.word("ret") {
                body.push(Stmt::Ret(self.expression(0)?));
            } else if self.word("if") {
                let cond = self.expression(0)?;
                let yes = self.block(&["else", "end"])?;
                let no = if self.word("else") {
                    self.block(&["end"])?
                } else { Vec::new() };
                if !self.word("end") { return Err("Missing end for if".into()); }
                body.push(Stmt::If(cond, yes, no));
            } else if self.word("loop") {
                let count = self.expression(0)?;
                let b = self.block(&["end"])?;
                if !self.word("end") { return Err("Missing end for loop".into()); }
                body.push(Stmt::Loop(count, b));
            } else if self.word("whl") {
                let cond = self.expression(0)?;
                let b = self.block(&["end"])?;
                if !self.word("end") { return Err("Missing end for whl".into()); }
                body.push(Stmt::While(cond, b));
            } else if self.word("brk") {
                body.push(Stmt::Break);
            } else if self.word("cnt") {
                body.push(Stmt::Continue);
            } else {
                let e = self.expression(0)?;
                if self.peek() == Some(&Token::Eq) {
                    self.take();
                    if let Expr::Var(n) = e {
                        body.push(Stmt::Assign(n, self.expression(0)?));
                    } else { return Err("Invalid assignment target".into()); }
                } else { body.push(Stmt::Expr(e)); }
            }

            while self.peek() == Some(&Token::Newline) { self.take(); }
        }
        Ok(body)
    }

    fn program(&mut self) -> Result<Vec<Function>, String> {
        let mut functions = Vec::new();
        self.skip();
        while self.peek().is_some() {
            if !self.word("func") { return Err("Expected func".into()); }
            let name = match self.take() {
                Some(Token::Id(n)) => n,
                _ => return Err("Expected function name".into()),
            };
            self.expect(Token::LParen)?;
            let mut params = Vec::new();
            if self.peek() != Some(&Token::RParen) {
                loop {
                    match self.take() {
                        Some(Token::Id(n)) => params.push(n),
                        _ => return Err("Expected parameter".into()),
                    }
                    if self.peek() != Some(&Token::Comma) { break; }
                    self.take();
                }
            }
            self.expect(Token::RParen)?;
            if self.peek() == Some(&Token::Arrow) {
                self.take();
                self.take();
            }
            let body = self.block(&["end"])?;
            if !self.word("end") { return Err(format!("Missing end for {name}")); }
            functions.push(Function { name, params, body });
            self.skip();
        }
        Ok(functions)
    }
}


#[derive(Clone, Copy, Debug, PartialEq)]
enum ValueKind {
    Int,
    Str,
}

struct Value {
    operand: String,
    kind: ValueKind,
}

struct Variable {
    pointer: String,
    kind: ValueKind,
}

struct Code {
    text: String,
    strings: Vec<String>,
    vars: HashMap<String, Variable>,
    signatures: HashMap<String, usize>,
    is_main: bool,
    next: usize,
    loops: Vec<(String, String)>,
    terminated: bool,
}

impl Code {
    fn new(signatures: HashMap<String, usize>, is_main: bool) -> Self {
        Self {
            text: String::new(),
            strings: Vec::new(),
            vars: HashMap::new(),
            signatures,
            is_main,
            next: 0,
            loops: Vec::new(),
            terminated: false,
        }
    }

    fn temp(&mut self) -> String {
        let n = format!("%v{}", self.next);
        self.next += 1;
        n
    }

    fn label(&mut self, prefix: &str) -> String {
        let n = format!("{prefix}{}", self.next);
        self.next += 1;
        n
    }

    fn emit(&mut self, text: &str) {
        self.text.push_str(text);
        self.text.push('\n');
    }

    fn llvm_type(kind: ValueKind) -> &'static str {
        match kind {
            ValueKind::Int => "i64",
            ValueKind::Str => "ptr",
        }
    }

    fn expr(&mut self, e: &Expr) -> Result<Value, String> {
        match e {
            Expr::Int(n) => Ok(Value {
                operand: n.to_string(),
                kind: ValueKind::Int,
            }),

            Expr::Str(s) => {
                let id = self.strings.len();
                self.strings.push(s.clone());

                let ptr = self.temp();
                let len = s.len() + 1;

                self.emit(&format!(
                    "{ptr} = getelementptr inbounds [{len} x i8], ptr @.s{id}, i64 0, i64 0"
                ));

                Ok(Value {
                    operand: ptr,
                    kind: ValueKind::Str,
                })
            }

            Expr::Var(name) => {
                let var = self.vars.get(name)
                    .ok_or_else(|| format!("Unknown variable: {name}"))?;

                let ptr = var.pointer.clone();
                let kind = var.kind;
                let value = self.temp();

                self.emit(&format!(
                    "{value} = load {}, ptr {ptr}",
                    Self::llvm_type(kind)
                ));

                Ok(Value {
                    operand: value,
                    kind,
                })
            }

            Expr::Bin(left, op, right) => {
                let a = self.expr(left)?;
                let b = self.expr(right)?;

                if a.kind != ValueKind::Int || b.kind != ValueKind::Int {
                    return Err(format!("Operator {op} requires integer operands"));
                }

                let result = self.temp();

                let instruction = match op.as_str() {
                    "+" => "add",
                    "-" => "sub",
                    "*" => "mul",
                    "/" => "sdiv",
                    "==" => "icmp eq",
                    "!=" => "icmp ne",
                    "<" => "icmp slt",
                    ">" => "icmp sgt",
                    "<=" => "icmp sle",
                    ">=" => "icmp sge",
                    _ => return Err(format!("Unsupported operator: {op}")),
                };

                self.emit(&format!(
                    "{result} = {instruction} i64 {}, {}",
                    a.operand, b.operand
                ));

                if matches!(op.as_str(), "==" | "!=" | "<" | ">" | "<=" | ">=") {
                    let converted = self.temp();
                    self.emit(&format!(
                        "{converted} = zext i1 {result} to i64"
                    ));

                    Ok(Value {
                        operand: converted,
                        kind: ValueKind::Int,
                    })
                } else {
                    Ok(Value {
                        operand: result,
                        kind: ValueKind::Int,
                    })
                }
            }

            Expr::Call(name, args) if name == "abs" && args.len() == 1 => {
                let value = self.expr(&args[0])?;

                if value.kind != ValueKind::Int {
                    return Err("abs() requires an integer".into());
                }

                let result = self.temp();

                self.emit(&format!(
                    "{result} = call i64 @anaconda_abs(i64 {})",
                    value.operand
                ));

                Ok(Value {
                    operand: result,
                    kind: ValueKind::Int,
                })
            }

            Expr::Call(name, args) => {
                let expected = self.signatures.get(name).copied()
                    .ok_or_else(|| format!("Unknown function: {name}"))?;

                if args.len() != expected {
                    return Err(format!(
                        "{name} expects {expected} arguments, got {}",
                        args.len()
                    ));
                }

                let mut values = Vec::new();
                for arg in args {
                    let value = self.expr(arg)?;
                    if value.kind != ValueKind::Int {
                        return Err(format!("{name}: arguments must be integers"));
                    }
                    values.push(value.operand);
                }

                let result = self.temp();
                let params = values.iter()
                    .map(|v| format!("i64 {v}"))
                    .collect::<Vec<_>>()
                    .join(", ");

                self.emit(&format!(
                    "{result} = call i64 @{name}({params})"
                ));

                Ok(Value {
                    operand: result,
                    kind: ValueKind::Int,
                })
            }
        }
    }

    fn condition(&mut self, expr: &Expr) -> Result<String, String> {
        let value = self.expr(expr)?;

        if value.kind != ValueKind::Int {
            return Err("Conditions must be integer expressions".into());
        }

        let result = self.temp();

        self.emit(&format!(
            "{result} = icmp ne i64 {}, 0",
            value.operand
        ));

        Ok(result)
    }

    fn statements(&mut self, body: &[Stmt]) -> Result<(), String> {
        for statement in body {
            if self.terminated {
                break;
            }

            match statement {
                Stmt::Print(expr) => {
                    let value = self.expr(expr)?;

                    match value.kind {
                        ValueKind::Str => {
                            self.emit(&format!(
                                "call i32 @puts(ptr {})",
                                value.operand
                            ));
                        }

                        ValueKind::Int => {
                            self.emit(&format!(
                                "call i32 (ptr, ...) @printf(ptr getelementptr inbounds ([5 x i8], ptr @fmt, i64 0, i64 0), i64 {})",
                                value.operand
                            ));
                        }
                    }
                }

                Stmt::Let(name, expr) => {
                    let value = self.expr(expr)?;
                    let pointer = self.temp();

                    self.emit(&format!(
                        "{pointer} = alloca {}",
                        Self::llvm_type(value.kind)
                    ));

                    self.emit(&format!(
                        "store {} {}, ptr {pointer}",
                        Self::llvm_type(value.kind),
                        value.operand
                    ));

                    self.vars.insert(name.clone(), Variable {
                        pointer,
                        kind: value.kind,
                    });
                }

                Stmt::Assign(name, expr) => {
                    let var = self.vars.get(name)
                        .ok_or_else(|| format!("Unknown variable: {name}"))?;

                    let pointer = var.pointer.clone();
                    let expected = var.kind;
                    let value = self.expr(expr)?;

                    if value.kind != expected {
                        return Err(format!("Type mismatch while assigning to {name}"));
                    }

                    self.emit(&format!(
                        "store {} {}, ptr {pointer}",
                        Self::llvm_type(expected),
                        value.operand
                    ));
                }

                Stmt::Ret(expr) => {
                    let value = self.expr(expr)?;

                    if value.kind != ValueKind::Int {
                        return Err("main must return an integer".into());
                    }

                    if self.is_main {
                        let result = self.temp();
                        self.emit(&format!(
                            "{result} = trunc i64 {} to i32",
                            value.operand
                        ));
                        self.emit(&format!("ret i32 {result}"));
                    } else {
                        self.emit(&format!("ret i64 {}", value.operand));
                    }
                    self.terminated = true;
                }

                Stmt::If(condition, yes, no) => {
                    let cond = self.condition(condition)?;

                    let yes_label = self.label("if");
                    let no_label = self.label("else");
                    let end_label = self.label("endif");

                    self.emit(&format!(
                        "br i1 {cond}, label %{yes_label}, label %{no_label}"
                    ));

                    self.emit(&format!("{yes_label}:"));
                    self.terminated = false;
                    self.statements(yes)?;
                    let yes_terminated = self.terminated;

                    if !yes_terminated {
                        self.emit(&format!("br label %{end_label}"));
                    }

                    self.emit(&format!("{no_label}:"));
                    self.terminated = false;
                    self.statements(no)?;
                    let no_terminated = self.terminated;

                    if !no_terminated {
                        self.emit(&format!("br label %{end_label}"));
                    }

                    if yes_terminated && no_terminated {
                        self.terminated = true;
                    } else {
                        self.emit(&format!("{end_label}:"));
                        self.terminated = false;
                    }
                }

                Stmt::Loop(count, body) => {
                    let count = self.expr(count)?;

                    if count.kind != ValueKind::Int {
                        return Err("loop count must be an integer".into());
                    }

                    let id = self.label("loop");
                    let body_label = format!("{id}_body");
                    let step_label = format!("{id}_step");
                    let exit_label = format!("{id}_exit");

                    let index = self.temp();

                    self.emit(&format!("{index} = alloca i64"));
                    self.emit(&format!("store i64 0, ptr {index}"));
                    self.emit(&format!("br label %{id}"));

                    self.emit(&format!("{id}:"));

                    let current = self.temp();
                    self.emit(&format!(
                        "{current} = load i64, ptr {index}"
                    ));

                    let compare = self.temp();
                    self.emit(&format!(
                        "{compare} = icmp slt i64 {current}, {}",
                        count.operand
                    ));

                    self.emit(&format!(
                        "br i1 {compare}, label %{body_label}, label %{exit_label}"
                    ));

                    self.emit(&format!("{body_label}:"));

                    self.loops.push((step_label.clone(), exit_label.clone()));
                    self.terminated = false;
                    self.statements(body)?;
                    self.loops.pop();

                    if !self.terminated {
                        self.emit(&format!("br label %{step_label}"));
                    }

                    self.emit(&format!("{step_label}:"));

                    let next = self.temp();
                    self.emit(&format!(
                        "{next} = add i64 {current}, 1"
                    ));
                    self.emit(&format!(
                        "store i64 {next}, ptr {index}"
                    ));
                    self.emit(&format!("br label %{id}"));

                    self.emit(&format!("{exit_label}:"));
                    self.terminated = false;
                }

                Stmt::While(condition, body) => {
                    let condition_label = self.label("while");
                    let body_label = format!("{condition_label}_body");
                    let exit_label = format!("{condition_label}_exit");

                    self.emit(&format!("br label %{condition_label}"));
                    self.emit(&format!("{condition_label}:"));

                    let cond = self.condition(condition)?;

                    self.emit(&format!(
                        "br i1 {cond}, label %{body_label}, label %{exit_label}"
                    ));

                    self.emit(&format!("{body_label}:"));

                    self.loops.push((condition_label.clone(), exit_label.clone()));
                    self.terminated = false;
                    self.statements(body)?;
                    self.loops.pop();

                    if !self.terminated {
                        self.emit(&format!("br label %{condition_label}"));
                    }

                    self.emit(&format!("{exit_label}:"));
                    self.terminated = false;
                }

                Stmt::Break => {
                    let (_, exit) = self.loops.last()
                        .cloned()
                        .ok_or_else(|| "brk outside a loop".to_string())?;

                    self.emit(&format!("br label %{exit}"));
                    self.terminated = true;
                }

                Stmt::Continue => {
                    let (next, _) = self.loops.last()
                        .cloned()
                        .ok_or_else(|| "cnt outside a loop".to_string())?;

                    self.emit(&format!("br label %{next}"));
                    self.terminated = true;
                }

                Stmt::Expr(expr) => {
                    self.expr(expr)?;
                }
            }
        }

        Ok(())
    }
}


pub fn compile(source: &str, target: &str) -> Result<String, String> {
    let tokens = lex(source)?;
    let mut parser = Parser { t: tokens, p: 0 };
    let functions = parser.program()?;

    let main = functions.iter()
        .find(|f| f.name == "main")
        .ok_or_else(|| "Missing func main()".to_string())?;

    if !main.params.is_empty() {
        return Err("main cannot have parameters".into());
    }

    let mut signatures = HashMap::new();
    for f in &functions {
        if signatures.insert(f.name.clone(), f.params.len()).is_some() {
            return Err(format!("Duplicate function: {}", f.name));
        }
    }

    let mut output = String::new();
    let mut globals = Vec::new();

    for f in &functions {
        let is_main = f.name == "main";
        let mut code = Code::new(signatures.clone(), is_main);

        let mut llvm_params = Vec::new();

        for (i, name) in f.params.iter().enumerate() {
            let arg = format!("%arg{i}");
            llvm_params.push(format!("i64 {arg}"));

            let ptr = code.temp();
            code.emit(&format!("{ptr} = alloca i64"));
            code.emit(&format!("store i64 {arg}, ptr {ptr}"));

            code.vars.insert(name.clone(), Variable {
                pointer: ptr,
                kind: ValueKind::Int,
            });
        }

        code.statements(&f.body)?;

        if !code.terminated {
            if is_main {
                code.emit("ret i32 0");
            } else {
                code.emit("ret i64 0");
            }
        }

        for (i, string) in code.strings.iter().enumerate() {
            let escaped = string.bytes().map(|b| {
                if (32..=126).contains(&b) && b != b'"' && b != b'\\' {
                    (b as char).to_string()
                } else {
                    format!("\\{b:02X}")
                }
            }).collect::<String>();

            globals.push(format!(
                "@.s{}_{} = private unnamed_addr constant [{} x i8] c\"{}\\00\"",
                f.name, i, string.len() + 1, escaped
            ));
        }

        let params = llvm_params.join(", ");
        let return_type = if is_main { "i32" } else { "i64" };

        output.push_str(&format!(
            "define {return_type} @{}({params}) {{\nentry:\n{}\n}}\n",
            f.name, code.text
        ));
    }

    let globals = globals.join("\n");

    Ok(format!(
        "target triple = \"{target}\"\n\
         @fmt = private unnamed_addr constant [5 x i8] c\"%ld\\0A\\00\"\n\
         declare i32 @puts(ptr)\n\
         declare i32 @printf(ptr, ...)\n\
         define i64 @anaconda_abs(i64 %x) {{\n\
         entry:\n\
         %c = icmp slt i64 %x, 0\n\
         %n = sub i64 0, %x\n\
         %r = select i1 %c, i64 %n, i64 %x\n\
         ret i64 %r\n\
         }}\n\
         {globals}\n\
         {output}"
    ))
}
