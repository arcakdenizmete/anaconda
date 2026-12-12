use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Debug, PartialEq, Eq)]
enum Ty {
    I8, I16, I32, I64, U8, U16, U32, U64,
    F32, F64, Bool, Str, Unit,
    Ptr(Box<Ty>),
    Ref(Box<Ty>),
    Array(Box<Ty>, usize),
    Named(String, Vec<Ty>),
    Param(String),
}

#[derive(Clone, Debug)]
struct Field {
    name: String,
    ty: Ty,
}

#[derive(Clone, Debug)]
struct StructDecl {
    name: String,
    params: Vec<String>,
    fields: Vec<Field>,
}

#[derive(Clone, Debug)]
struct EnumDecl {
    name: String,
    params: Vec<String>,
    variants: Vec<(String, Vec<Ty>)>,
}

#[derive(Default)]
struct Program {
    structs: BTreeMap<String, StructDecl>,
    enums: BTreeMap<String, EnumDecl>,
    instances: Vec<(String, Vec<Ty>)>,
}

struct TypeParser {
    chars: Vec<char>,
    pos: usize,
}

impl TypeParser {
    fn new(s: &str) -> Self {
        Self { chars: s.chars().collect(), pos: 0 }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn eat(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        Some(c)
    }

    fn spaces(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.eat();
        }
    }

    fn identifier(&mut self) -> Result<String, String> {
        self.spaces();
        let start = self.pos;

        while self.peek().is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
            self.eat();
        }

        if start == self.pos {
            return Err("Expected type identifier".into());
        }

        Ok(self.chars[start..self.pos].iter().collect())
    }

    fn ty(&mut self) -> Result<Ty, String> {
        self.spaces();

        match self.peek() {
            Some('*') => {
                self.eat();
                return Ok(Ty::Ptr(Box::new(self.ty()?)));
            }
            Some('&') => {
                self.eat();
                return Ok(Ty::Ref(Box::new(self.ty()?)));
            }
            Some('[') => {
                self.eat();
                let inner = self.ty()?;
                self.spaces();

                if self.eat() != Some(';') {
                    return Err("Expected ';' in array type".into());
                }

                self.spaces();
                let start = self.pos;

                while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                    self.eat();
                }

                let count: usize = self.chars[start..self.pos]
                    .iter().collect::<String>()
                    .parse()
                    .map_err(|_| "Invalid array length")?;

                self.spaces();

                if self.eat() != Some(']') {
                    return Err("Expected ']' in array type".into());
                }

                return Ok(Ty::Array(Box::new(inner), count));
            }
            _ => {}
        }

        let name = self.identifier()?;

        let primitive = match name.as_str() {
            "i8" => Some(Ty::I8),
            "i16" => Some(Ty::I16),
            "i32" => Some(Ty::I32),
            "i64" => Some(Ty::I64),
            "u8" => Some(Ty::U8),
            "u16" => Some(Ty::U16),
            "u32" => Some(Ty::U32),
            "u64" => Some(Ty::U64),
            "f32" => Some(Ty::F32),
            "f64" => Some(Ty::F64),
            "bool" => Some(Ty::Bool),
            "str" => Some(Ty::Str),
            "void" => Some(Ty::Unit),
            _ => None,
        };

        if let Some(t) = primitive {
            return Ok(t);
        }

        self.spaces();

        let mut args = Vec::new();

        if self.peek() == Some('<') {
            self.eat();

            loop {
                args.push(self.ty()?);
                self.spaces();

                match self.eat() {
                    Some(',') => continue,
                    Some('>') => break,
                    _ => return Err(format!("Expected ',' or '>' in {name}")),
                }
            }
        }

        Ok(Ty::Named(name, args))
    }

    fn finish(mut self) -> Result<Ty, String> {
        let ty = self.ty()?;
        self.spaces();

        if self.peek().is_some() {
            return Err("Unexpected characters after type".into());
        }

        Ok(ty)
    }
}

fn parse_generics(s: &str) -> Result<(String, Vec<String>), String> {
    let s = s.trim();

    let Some(open) = s.find('<') else {
        if s.is_empty() {
            return Err("Missing declaration name".into());
        }
        return Ok((s.to_string(), Vec::new()));
    };

    if !s.ends_with('>') {
        return Err(format!("Invalid generic declaration: {s}"));
    }

    let name = s[..open].trim().to_string();
    let params = s[open + 1..s.len() - 1]
        .split(',')
        .map(|x| x.trim().to_string())
        .collect::<Vec<_>>();

    if name.is_empty() || params.iter().any(String::is_empty) {
        return Err(format!("Invalid generic declaration: {s}"));
    }

    let mut seen = std::collections::HashSet::new();

    for param in &params {
        if !param.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            || !seen.insert(param)
        {
            return Err(format!("Invalid or duplicate generic parameter: {param}"));
        }
    }

    Ok((name, params))
}

fn split_variant(s: &str) -> Result<(String, Vec<Ty>), String> {
    let s = s.trim();

    let Some(open) = s.find('(') else {
        return Ok((s.to_string(), Vec::new()));
    };

    if !s.ends_with(')') {
        return Err(format!("Invalid enum variant: {s}"));
    }

    let name = s[..open].trim().to_string();
    let args = &s[open + 1..s.len() - 1];

    let mut types = Vec::new();

    if !args.trim().is_empty() {
        let mut start = 0;
        let mut depth = 0i32;

        for (i, c) in args.char_indices() {
            match c {
                '<' | '[' => depth += 1,
                '>' | ']' => depth -= 1,
                ',' if depth == 0 => {
                    types.push(TypeParser::new(args[start..i].trim()).finish()?);
                    start = i + 1;
                }
                _ => {}
            }
        }

        types.push(TypeParser::new(args[start..].trim()).finish()?);
    }

    Ok((name, types))
}

fn parse(source: &str) -> Result<Program, String> {
    let mut program = Program::default();
    let lines = source.lines().collect::<Vec<_>>();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];

        if line.contains('\t') {
            return Err(format!("Line {}: tabs are forbidden", i + 1));
        }

        let trimmed = line.trim();

        if trimmed.is_empty() || trimmed.starts_with('#') {
            i += 1;
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("instantiate ") {
            let ty = TypeParser::new(rest).finish()?;

            match ty {
                Ty::Named(name, args) => program.instances.push((name, args)),
                _ => return Err(format!("Line {}: expected generic type", i + 1)),
            }

            i += 1;
            continue;
        }

        let (is_struct, rest) = if let Some(v) = trimmed.strip_prefix("struct ") {
            (true, v)
        } else if let Some(v) = trimmed.strip_prefix("enum ") {
            (false, v)
        } else {
            return Err(format!(
                "Line {}: expected struct, enum or instantiate declaration",
                i + 1
            ));
        };

        if line.starts_with(' ') {
            return Err(format!("Line {}: declaration must start at column 1", i + 1));
        }

        let (name, params) = parse_generics(rest)?;

        if program.structs.contains_key(&name) || program.enums.contains_key(&name) {
            return Err(format!("Duplicate type declaration: {name}"));
        }

        i += 1;
        let mut body = Vec::new();

        while i < lines.len() {
            let current = lines[i];

            if current.trim().is_empty() || current.trim().starts_with('#') {
                i += 1;
                continue;
            }

            if current.starts_with("    ") {
                if current.starts_with("     ") || current.contains('\t') {
                    return Err(format!("Line {}: use exactly 4 spaces", i + 1));
                }

                body.push(current[4..].trim().to_string());
                i += 1;
            } else {
                break;
            }
        }

        if body.is_empty() {
            return Err(format!("Type {name} has an empty body"));
        }

        if is_struct {
            let mut fields = Vec::new();

            for entry in body {
                let (field_name, field_ty) = entry
                    .split_once(':')
                    .ok_or_else(|| format!("Invalid field declaration: {entry}"))?;

                fields.push(Field {
                    name: field_name.trim().to_string(),
                    ty: TypeParser::new(field_ty.trim()).finish()?,
                });
            }

            let mut seen = std::collections::HashSet::new();

            for field in &fields {
                if !seen.insert(&field.name) {
                    return Err(format!("Duplicate field: {}", field.name));
                }
            }

            program.structs.insert(name.clone(), StructDecl {
                name,
                params,
                fields,
            });
        } else {
            let mut variants = Vec::new();

            for entry in body {
                variants.push(split_variant(&entry)?);
            }

            let mut seen = std::collections::HashSet::new();

            for (variant, _) in &variants {
                if !seen.insert(variant) {
                    return Err(format!("Duplicate enum variant: {variant}"));
                }
            }

            program.enums.insert(name.clone(), EnumDecl {
                name,
                params,
                variants,
            });
        }
    }

    Ok(program)
}

fn substitute(ty: &Ty, map: &HashMap<String, Ty>) -> Ty {
    match ty {
        Ty::Param(name) => map.get(name).cloned().unwrap_or_else(|| ty.clone()),
        Ty::Ptr(t) => Ty::Ptr(Box::new(substitute(t, map))),
        Ty::Ref(t) => Ty::Ref(Box::new(substitute(t, map))),
        Ty::Array(t, n) => Ty::Array(Box::new(substitute(t, map)), *n),
        Ty::Named(name, args) => Ty::Named(
            name.clone(),
            args.iter().map(|x| substitute(x, map)).collect(),
        ),
        _ => ty.clone(),
    }
}

fn llvm_type(ty: &Ty, program: &Program, params: &HashMap<String, Ty>) -> Result<String, String> {
    Ok(match ty {
        Ty::I8 | Ty::U8 => "i8".into(),
        Ty::I16 | Ty::U16 => "i16".into(),
        Ty::I32 | Ty::U32 => "i32".into(),
        Ty::I64 | Ty::U64 => "i64".into(),
        Ty::F32 => "float".into(),
        Ty::F64 => "double".into(),
        Ty::Bool => "i1".into(),
        Ty::Str | Ty::Ptr(_) | Ty::Ref(_) => "ptr".into(),
        Ty::Unit => "void".into(),
        Ty::Array(inner, count) => {
            format!("[{} x {}]", count, llvm_type(inner, program, params)?)
        }
        Ty::Param(name) => {
            let resolved = params.get(name)
                .ok_or_else(|| format!("Unresolved generic parameter: {name}"))?;
            llvm_type(resolved, program, params)?
        }
        Ty::Named(name, args) => {
            if let Some(alias) = params.get(name) {
                llvm_type(alias, program, params)?
            } else if args.is_empty()
                && !program.structs.contains_key(name)
                && !program.enums.contains_key(name)
            {
                return Err(format!("Unknown type: {name}"));
            } else {
                let suffix = if args.is_empty() {
                    String::new()
                } else {
                    format!(
                        "${}",
                        args.iter()
                            .map(|a| llvm_type(a, program, params))
                            .collect::<Result<Vec<_>, _>>()?
                            .join("$")
                    )
                };

                format!("%{}{}", name, suffix)
            }
        }
    })
}

fn emit_instance(
    name: &str,
    args: &[Ty],
    program: &Program,
) -> Result<String, String> {
    let (generic_params, fields, enum_variants) =
        if let Some(s) = program.structs.get(name) {
            (s.params.clone(), Some(s.fields.clone()), None)
        } else if let Some(e) = program.enums.get(name) {
            (e.params.clone(), None, Some(e.variants.clone()))
        } else {
            return Err(format!("Unknown generic type: {name}"));
        };

    if generic_params.len() != args.len() {
        return Err(format!(
            "{} expects {} generic arguments, got {}",
            name, generic_params.len(), args.len()
        ));
    }

    let substitutions = generic_params
        .iter()
        .cloned()
        .zip(args.iter().cloned())
        .collect::<HashMap<_, _>>();

    let suffix = args.iter()
        .map(|a| llvm_type(a, program, &HashMap::new()))
        .collect::<Result<Vec<_>, _>>()?
        .join("$");

    let llvm_name = format!("%{}${}", name, suffix);

    if let Some(fields) = fields {
        let mut types = Vec::new();

        for field in fields {
            let resolved = substitute(&field.ty, &substitutions);
            types.push(llvm_type(&resolved, program, &substitutions)?);
        }

        Ok(format!("{} = type {{ {} }}", llvm_name, types.join(", ")))
    } else {
        // Enum ABI: i32 discriminant + ptr payload.
        // Payload allocation/ownership is handled by the runtime.
        let _ = enum_variants;
        Ok(format!("{} = type {{ i32, ptr }}", llvm_name))
    }
}

fn emit(program: &Program) -> Result<String, String> {
    let mut output = String::from("; Anaconda generated LLVM IR type declarations\n");

    for decl in program.structs.values() {
        if !decl.params.is_empty() {
            continue;
        }

        let fields = decl.fields.iter()
            .map(|field| llvm_type(&field.ty, program, &HashMap::new()))
            .collect::<Result<Vec<_>, _>>()?;

        output.push_str(&format!(
            "%{} = type {{ {} }}\n",
            decl.name,
            fields.join(", ")
        ));
    }

    for decl in program.enums.values() {
        if !decl.params.is_empty() {
            continue;
        }

        output.push_str(&format!(
            "%{} = type {{ i32, ptr }}\n",
            decl.name
        ));
    }

    let mut emitted = std::collections::HashSet::new();

    for (name, args) in &program.instances {
        let text = emit_instance(name, args, program)?;

        if emitted.insert(text.clone()) {
            output.push_str(&text);
            output.push('\n');
        }
    }

    Ok(output)
}

/// Parses type declarations and generates LLVM IR type definitions.
pub fn compile_declarations(source: &str) -> Result<String, String> {
    let program = parse(source)?;
    emit(&program)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_struct_and_emits_llvm() {
        let source = "struct Point\n    x: i64\n    y: f64\n";
        let ir = compile_declarations(source).unwrap();
        assert!(ir.contains("%Point = type { i64, double }"));
    }

    #[test]
    fn parses_enum() {
        let source = "enum Maybe\n    None\n    Some(i64)\n";
        let ir = compile_declarations(source).unwrap();
        assert!(ir.contains("%Maybe = type { i32, ptr }"));
    }

    #[test]
    fn parses_generic_struct() {
        let source = "struct Box<T>\n    value: T\ninstantiate Box<i64>\n";
        let ir = compile_declarations(source).unwrap();
        assert!(ir.contains("%Box$i64 = type { i64 }"));
    }

    #[test]
    fn parses_pointer_and_reference() {
        let source = "struct Links\n    first: *i64\n    second: &i32\n";
        let ir = compile_declarations(source).unwrap();
        assert!(ir.contains("%Links = type { ptr, ptr }"));
    }

    #[test]
    fn parses_nested_generic_types() {
        let source = "struct Box<T>\n    value: T\nstruct Pair\n    item: Box<i64>\n";
        let ir = compile_declarations(source).unwrap();
        assert!(ir.contains("%Pair = type { %Box$i64 }"));
    }
}
