use std::{fs, process::Command};

#[derive(Clone, Debug)]
enum Token {
    Ident(String),
    Number(i64),
    String(String),
    Symbol(char),
    Operator(String),
    Arrow,
    Eof,
}

struct Lexer {
    chars: Vec<char>,
    pos: usize,
}

impl Lexer {
    fn new(source: &str) -> Self {
        Self {
            chars: source.chars().collect(),
            pos: 0,
        }
    }

    fn peek(&self) -> char {
        *self.chars.get(self.pos).unwrap_or(&'\0')
    }

    fn next(&mut self) -> char {
        let c = self.peek();
        if self.pos < self.chars.len() {
            self.pos += 1;
        }
        c
    }

    fn tokenize(&mut self) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();

        loop {
            let c = self.peek();

            if c == '\0' {
                tokens.push(Token::Eof);
                break;
            }

            if c.is_whitespace() {
                self.next();
                continue;
            }

            if c == '#' {
                while self.peek() != '\n' && self.peek() != '\0' {
                    self.next();
                }
                continue;
            }

            if c.is_ascii_alphabetic() || c == '_' {
                let mut name = String::new();

                while self.peek().is_ascii_alphanumeric()
                    || self.peek() == '_'
                    || self.peek() == '.'
                {
                    name.push(self.next());
                }

                tokens.push(Token::Ident(name));
                continue;
            }

            if c.is_ascii_digit() {
                let mut number = String::new();

                while self.peek().is_ascii_digit() {
                    number.push(self.next());
                }

                tokens.push(Token::Number(
                    number.parse().map_err(|_| "Invalid integer")?
                ));
                continue;
            }

            if c == '"' {
                self.next();
                let mut value = String::new();

                while self.peek() != '"' && self.peek() != '\0' {
                    let x = self.next();

                    if x == '\\' {
                        let escaped = self.next();

                        value.push(match escaped {
                            'n' => '\n',
                            'r' => '\r',
                            't' => '\t',
                            '"' => '"',
                            '\\' => '\\',
                            other => other,
                        });
                    } else {
                        value.push(x);
                    }
                }

                if self.next() != '"' {
                    return Err("Unterminated string".into());
                }

                tokens.push(Token::String(value));
                continue;
            }

            if c == '-' && self.chars.get(self.pos + 1) == Some(&'>') {
                self.next();
                self.next();
                tokens.push(Token::Arrow);
                continue;
            }

            let two: String = self.chars.iter()
                .skip(self.pos)
                .take(2)
                .collect();

            if ["==", "!=", "<=", ">=", "&&", "||"].contains(&two.as_str()) {
                self.next();
                self.next();
                tokens.push(Token::Operator(two));
                continue;
            }

            if "+-*/%=<>!".contains(c) {
                self.next();
                tokens.push(Token::Operator(c.to_string()));
                continue;
            }

            if "{}(),:;[]".contains(c) {
                self.next();
                tokens.push(Token::Symbol(c));
                continue;
            }

            return Err(format!("Unexpected character: {c}"));
        }

        Ok(tokens)
    }
}

#[derive(Clone)]
enum Expr {
    Integer(i64),
    String(String),
    Variable(String),
    Binary(Box<Expr>, String, Box<Expr>),
    Negate(Box<Expr>),
}

enum Statement {
    Let(String, Expr),
    Print(Expr),
    Return(Expr),
    Expression(Expr),
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn current(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or(&Token::Eof)
    }

    fn take(&mut self) -> Token {
        let token = self.current().clone();
        self.pos += 1;
        token
    }

    fn symbol(&mut self, expected: char) -> bool {
        if matches!(self.current(), Token::Symbol(c) if *c == expected) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn identifier(&mut self) -> Result<String, String> {
        match self.take() {
            Token::Ident(s) => Ok(s),
            other => Err(format!("Expected identifier, got {other:?}")),
        }
    }

    fn expect_word(&mut self, word: &str) -> Result<(), String> {
        let actual = self.identifier()?;

        if actual == word {
            Ok(())
        } else {
            Err(format!("Expected {word}, got {actual}"))
        }
    }

    fn parse(mut self) -> Result<Vec<Statement>, String> {
        self.expect_word("func")?;
        self.expect_word("main")?;

        if !self.symbol('(') || !self.symbol(')') {
            return Err("Expected main()".into());
        }

        if matches!(self.current(), Token::Arrow) {
            self.take();
            self.identifier()?;
        }

        if !self.symbol('{') {
            return Err("Expected '{'".into());
        }

        let mut body = Vec::new();

        while !self.symbol('}') {
            if matches!(self.current(), Token::Eof) {
                return Err("Missing '}'".into());
            }

            body.push(self.statement()?);
            self.symbol(';');
        }

        if !matches!(self.current(), Token::Eof) {
            return Err("Unexpected content after main".into());
        }

        Ok(body)
    }

    fn precedence(op: &str) -> u8 {
        match op {
            "==" | "!=" | "<" | ">" | "<=" | ">=" => 1,
            "+" | "-" => 2,
            "*" | "/" | "%" => 3,
            _ => 0,
        }
    }

    fn expression(&mut self, min: u8) -> Result<Expr, String> {
        let mut left = match self.take() {
            Token::Number(n) => Expr::Integer(n),
            Token::String(s) => Expr::String(s),
            Token::Ident(s) => Expr::Variable(s),

            Token::Operator(op) if op == "-" => {
                Expr::Negate(Box::new(self.expression(4)?))
            }

            Token::Symbol('(') => {
                let expr = self.expression(0)?;

                if !self.symbol(')') {
                    return Err("Expected ')'".into());
                }

                expr
            }

            other => return Err(format!("Expected expression, got {other:?}")),
        };

        loop {
            let op = match self.current() {
                Token::Operator(s) if Self::precedence(s) > min => s.clone(),
                _ => break,
            };

            self.take();
            let right = self.expression(Self::precedence(&op))?;

            left = Expr::Binary(Box::new(left), op, Box::new(right));
        }

        Ok(left)
    }

    fn statement(&mut self) -> Result<Statement, String> {
        if matches!(self.current(), Token::Ident(s) if s == "let" || s == "cons") {
            self.take();
            let name = self.identifier()?;

            if self.symbol(':') {
                self.identifier()?;
            }

            if !matches!(self.take(), Token::Operator(op) if op == "=") {
                return Err("Expected '='".into());
            }

            return Ok(Statement::Let(name, self.expression(0)?));
        }

        if matches!(self.current(), Token::Ident(s) if s == "prnt") {
            self.take();

            let parenthesized = self.symbol('(');
            let expr = self.expression(0)?;

            if parenthesized && !self.symbol(')') {
                return Err("Expected ')' after prnt".into());
            }

            return Ok(Statement::Print(expr));
        }

        if matches!(self.current(), Token::Ident(s) if s == "ret") {
            self.take();
            return Ok(Statement::Return(self.expression(0)?));
        }

        Ok(Statement::Expression(self.expression(0)?))
    }
}

struct Generator {
    code: String,
    variables: Vec<(String, String)>,
    strings: Vec<(String, Vec<u8>)>,
    counter: usize,
    dialect: String,
}

impl Generator {
    fn new(dialect: &str) -> Self {
        Self {
            code: String::new(),
            variables: Vec::new(),
            strings: Vec::new(),
            counter: 0,
            dialect: dialect.into(),
        }
    }

    fn emit(&mut self, line: &str) {
        self.code.push_str(line);
        self.code.push('\n');
    }

    fn label(&mut self) -> String {
        let label = format!("an_string_{}", self.counter);
        self.counter += 1;
        label
    }

    fn expression(&mut self, expr: &Expr) -> Result<(), String> {
        match expr {
            Expr::Integer(n) => {
                self.emit(&format!("    mov rax, {n}"));
            }

            Expr::String(s) => {
                let label = self.label();
                self.strings.push((label.clone(), s.as_bytes().to_vec()));

                self.emit(&format!("    lea rsi, [rel {label}]"));
                self.emit(&format!("    mov rdx, {}", s.len()));
                self.emit("    mov rdi, 1");
                self.emit("    mov rax, 1");
                self.emit("    syscall");
                self.emit("    xor rax, rax");
            }

            Expr::Variable(name) => {
                let slot = self.variables.iter()
                    .find(|(n, _)| n == name)
                    .map(|(_, slot)| slot.clone())
                    .ok_or_else(|| format!("Unknown variable: {name}"))?;

                self.emit(&format!("    mov rax, [rel {slot}]"));
            }

            Expr::Negate(inner) => {
                self.expression(inner)?;
                self.emit("    neg rax");
            }

            Expr::Binary(left, op, right) => {
                self.expression(left)?;
                self.emit("    push rax");

                self.expression(right)?;
                self.emit("    mov rbx, rax");
                self.emit("    pop rax");

                match op.as_str() {
                    "+" => self.emit("    add rax, rbx"),
                    "-" => self.emit("    sub rax, rbx"),
                    "*" => self.emit("    imul rax, rbx"),

                    "/" => {
                        self.emit("    cqo");
                        self.emit("    idiv rbx");
                    }

                    "%" => {
                        self.emit("    cqo");
                        self.emit("    idiv rbx");
                        self.emit("    mov rax, rdx");
                    }

                    _ => return Err(format!("Unsupported operator: {op}")),
                }
            }
        }

        Ok(())
    }

    fn generate(mut self, body: &[Statement]) -> Result<String, String> {
        self.emit("global _start");
        self.emit("section .text");
        self.emit("_start:");

        for statement in body {
            match statement {
                Statement::Let(name, expr) => {
                    self.expression(expr)?;

                    let slot = format!("an_var_{}", self.variables.len());
                    self.variables.push((name.clone(), slot.clone()));

                    self.emit(&format!("    mov [rel {slot}], rax"));
                }

                Statement::Print(expr) => {
                    match expr {
                        Expr::String(_) => self.expression(expr)?,
                        _ => return Err("prnt currently supports string literals only".into()),
                    }
                }

                Statement::Return(expr) => {
                    self.expression(expr)?;
                    self.emit("    mov rdi, rax");
                    self.emit("    mov rax, 60");
                    self.emit("    syscall");
                }

                Statement::Expression(expr) => {
                    self.expression(expr)?;
                }
            }
        }

        self.emit("    xor rdi, rdi");
        self.emit("    mov rax, 60");
        self.emit("    syscall");

        let mut output = String::new();

        if self.dialect == "nasm" {
            output.push_str("default rel\n");
            output.push_str(&self.code);
            output.push_str("section .data\n");

            for (_, slot) in &self.variables {
                output.push_str(&format!("{slot}: dq 0\n"));
            }

            for (label, bytes) in &self.strings {
                output.push_str(&format!("{label}: db "));

                for (i, byte) in bytes.iter().enumerate() {
                    if i > 0 {
                        output.push_str(", ");
                    }
                    output.push_str(&byte.to_string());
                }

                output.push('\n');
            }
        } else {
            output.push_str(".intel_syntax noprefix\n");
            output.push_str(".section .text\n.globl _start\n");
            output.push_str(&self.code.replace("global _start\nsection .text\n", ""));

            output.push_str(".section .data\n");

            for (_, slot) in &self.variables {
                output.push_str(&format!("{slot}: .quad 0\n"));
            }

            for (label, bytes) in &self.strings {
                output.push_str(&format!("{label}: .byte "));

                for (i, byte) in bytes.iter().enumerate() {
                    if i > 0 {
                        output.push_str(", ");
                    }
                    output.push_str(&byte.to_string());
                }

                output.push('\n');
            }
        }

        Ok(output)
    }
}

pub fn compile_file(
    input: &str,
    output: &str,
    target: &str,
    dialect: &str,
    link: bool,
) -> Result<(), String> {
    let source = fs::read_to_string(input)
        .map_err(|e| format!("Cannot read source: {e}"))?;

    let tokens = Lexer::new(&source).tokenize()?;
    let ast = Parser::new(tokens).parse()?;
    let assembly = Generator::new(dialect).generate(&ast)?;

    if !link {
        return fs::write(output, assembly).map_err(|e| e.to_string());
    }

    let asm_file = format!("{output}.{}", if dialect == "nasm" { "asm" } else { "s" });
    let object_file = format!("{output}.o");

    fs::write(&asm_file, assembly).map_err(|e| e.to_string())?;

    let status = if dialect == "nasm" {
        Command::new("nasm")
            .args(["-f", "elf64", &asm_file, "-o", &object_file])
            .status()
    } else {
        Command::new("as")
            .args(["--64", &asm_file, "-o", &object_file])
            .status()
    }
    .map_err(|e| format!("Assembler unavailable: {e}"))?;

    if !status.success() {
        return Err("Assembler failed".into());
    }

    let status = Command::new("ld")
        .args(["-o", output, &object_file, "-e", "_start", "-static", "-nostdlib"])
        .status()
        .map_err(|e| format!("Linker unavailable: {e}"))?;

    if !status.success() {
        return Err("Linker failed".into());
    }

    let _ = fs::remove_file(object_file);

    let _ = target;
    Ok(())
}
