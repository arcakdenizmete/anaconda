use std::{fs, process::Command};

#[derive(Clone)]
struct Function {
    name: String,
    params: Vec<(String, String)>,
    ret: String,
}

fn ctype(t: &str) -> Result<&'static str, String> {
    match t.trim() {
        "i8" => Ok("int8_t"),
        "i16" => Ok("int16_t"),
        "i32" => Ok("int32_t"),
        "i64" => Ok("int64_t"),
        "i128" => Ok("__int128"),
        "u8" => Ok("uint8_t"),
        "u16" => Ok("uint16_t"),
        "u32" => Ok("uint32_t"),
        "u64" => Ok("uint64_t"),
        "u128" => Ok("unsigned __int128"),
        "f32" => Ok("float"),
        "f64" => Ok("double"),
        "bool" => Ok("bool"),
        "str" => Ok("const char *"),
        "void" => Ok("void"),
        other => Err(format!("Unknown type: {other}")),
    }
}

fn identifier(s: &str) -> bool {
    let mut chars = s.chars();

    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn parse_function(line: &str) -> Result<Function, String> {
    let declaration = line
        .strip_prefix("func ")
        .ok_or("Expected func")?;

    let (name, rest) = declaration
        .split_once('(')
        .ok_or("Expected '(' in function declaration")?;

    let (params_text, return_text) = rest
        .split_once(')')
        .ok_or("Expected ')' in function declaration")?;

    let name = name.trim();

    if !identifier(name) {
        return Err(format!("Invalid function name: {name}"));
    }

    let mut params = Vec::new();

    for param in params_text.split(',').map(str::trim) {
        if param.is_empty() {
            continue;
        }

        let (param_name, param_type) = param
            .split_once(':')
            .ok_or_else(|| format!("Invalid parameter: {param}"))?;

        let param_name = param_name.trim();
        let param_type = param_type.trim();

        if !identifier(param_name) {
            return Err(format!("Invalid parameter name: {param_name}"));
        }

        ctype(param_type)?;

        params.push((param_name.to_string(), param_type.to_string()));
    }

    let return_text = return_text.trim();

    let ret = if return_text.is_empty() {
        if name == "main" { "i32" } else { "void" }
    } else {
        return_text
            .strip_prefix("->")
            .ok_or("Expected -> before return type")?
            .trim()
    };

    ctype(ret)?;

    if name == "main" && ret != "i32" {
        return Err("main must return i32".into());
    }

    Ok(Function {
        name: name.to_string(),
        params,
        ret: ret.to_string(),
    })
}

fn signature(f: &Function) -> Result<String, String> {
    let ret = ctype(&f.ret)?;

    let args = if f.params.is_empty() {
        "void".to_string()
    } else {
        f.params
            .iter()
            .map(|(name, ty)| {
                Ok(format!("{} {}", ctype(ty)?, name))
            })
            .collect::<Result<Vec<_>, String>>()?
            .join(", ")
    };

    Ok(format!("{ret} {}({args})", f.name))
}

fn translate(source: &str) -> Result<String, String> {
    let lines: Vec<&str> = source.lines().collect();
    let mut functions = Vec::new();

    // First pass: collect function signatures.
    for (index, raw) in lines.iter().enumerate() {
        let line = raw.trim();

        if line.starts_with("func ") {
            let function = parse_function(line)
                .map_err(|e| format!("Line {}: {e}", index + 1))?;

            if functions.iter().any(|f: &Function| f.name == function.name) {
                return Err(format!(
                    "Line {}: duplicate function {}",
                    index + 1,
                    function.name
                ));
            }

            functions.push(function);
        }
    }

    if !functions.iter().any(|f| f.name == "main") {
        return Err("Missing func main()".into());
    }

    let mut output = String::from(
        "#include <stdio.h>\n\
         #include <stdint.h>\n\
         #include <stdbool.h>\n\n"
    );

    // Function prototypes allow recursion and forward calls.
    for function in &functions {
        output.push_str(&signature(function)?);
        output.push_str(";\n");
    }

    output.push('\n');

    let mut active_function: Option<String> = None;
    let mut blocks: Vec<&str> = Vec::new();

    for (index, raw) in lines.iter().enumerate() {
        let line = raw.trim();
        let number = index + 1;

        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        if line.starts_with("func ") {
            if active_function.is_some() {
                return Err(format!("Line {number}: nested functions are not supported"));
            }

            let function = parse_function(line)
                .map_err(|e| format!("Line {number}: {e}"))?;

            output.push_str(&signature(&function)?);
            output.push_str(" {\n");

            active_function = Some(function.name);
            blocks.push("func");
            continue;
        }

        if active_function.is_none() {
            return Err(format!("Line {number}: instruction outside function"));
        }

        if line == "end" {
            let block = blocks.pop()
                .ok_or_else(|| format!("Line {number}: unexpected end"))?;

            if block == "func" {
                if active_function.as_deref() == Some("main") {
                    output.push_str("return 0;\n");
                }

                active_function = None;
            }

            output.push_str("}\n");
            continue;
        }

        if let Some(value) = line.strip_prefix("ret") {
            let value = value.trim();

            if value.is_empty() {
                output.push_str("return;\n");
            } else {
                output.push_str(&format!("return {value};\n"));
            }

            continue;
        }

        if let Some(value) = line.strip_prefix("let ") {
            let (declaration, expression) = value
                .split_once('=')
                .ok_or_else(|| format!("Line {number}: expected let name = value"))?;

            let declaration = declaration.trim();
            let expression = expression.trim();

            if let Some((name, ty)) = declaration.split_once(':') {
                let name = name.trim();
                let ty = ctype(ty.trim())
                    .map_err(|e| format!("Line {number}: {e}"))?;

                if !identifier(name) {
                    return Err(format!("Line {number}: invalid variable name"));
                }

                output.push_str(&format!("{ty} {name} = {expression};\n"));
            } else {
                if !identifier(declaration) {
                    return Err(format!("Line {number}: invalid variable name"));
                }

                output.push_str(&format!(
                    "__auto_type {declaration} = {expression};\n"
                ));
            }

            continue;
        }

        if let Some(value) = line.strip_prefix("cons ") {
            let (declaration, expression) = value
                .split_once('=')
                .ok_or_else(|| format!("Line {number}: expected cons name = value"))?;

            let (name, ty) = declaration
                .trim()
                .split_once(':')
                .ok_or_else(|| format!(
                    "Line {number}: constants require an explicit type"
                ))?;

            let name = name.trim();
            let ty = ctype(ty.trim())
                .map_err(|e| format!("Line {number}: {e}"))?;

            if !identifier(name) {
                return Err(format!("Line {number}: invalid constant name"));
            }

            output.push_str(&format!(
                "const {ty} {name} = {};\n",
                expression.trim()
            ));

            continue;
        }

        if let Some(condition) = line.strip_prefix("if ") {
            output.push_str(&format!("if ({condition}) {{\n"));
            blocks.push("if");
            continue;
        }

        if let Some(condition) = line.strip_prefix("elif ") {
            if blocks.last() != Some(&"if") {
                return Err(format!("Line {number}: elif without if"));
            }

            output.push_str(&format!("}} else if ({condition}) {{\n"));
            continue;
        }

        if line == "else" {
            if blocks.last() != Some(&"if") {
                return Err(format!("Line {number}: else without if"));
            }

            output.push_str("} else {\n");
            continue;
        }

        if let Some(count) = line.strip_prefix("loop ") {
            let count: u64 = count.trim()
                .parse()
                .map_err(|_| format!("Line {number}: loop requires an integer"))?;

            output.push_str(&format!(
                "for (uint64_t __anaconda_i = 0; __anaconda_i < {count}; ++__anaconda_i) {{\n"
            ));

            blocks.push("loop");
            continue;
        }

        if let Some(condition) = line.strip_prefix("whl ") {
            output.push_str(&format!("while ({condition}) {{\n"));
            blocks.push("whl");
            continue;
        }

        if line == "brk" {
            output.push_str("break;\n");
            continue;
        }

        if line == "cnt" {
            output.push_str("continue;\n");
            continue;
        }

        if let Some(value) = line.strip_prefix("prnt(") {
            let value = value.strip_suffix(')')
                .ok_or_else(|| format!("Line {number}: missing ')'"))?
                .trim();

            if value.starts_with('"') {
                output.push_str(&format!("puts({value});\n"));
            } else if value.contains('.') {
                output.push_str(&format!(
                    "printf(\"%g\\n\", (double)({value}));\n"
                ));
            } else {
                output.push_str(&format!(
                    "printf(\"%lld\\n\", (long long)({value}));\n"
                ));
            }

            continue;
        }

        // Simple assignment.
        if let Some((left, right)) = line.split_once('=') {
            let left = left.trim();

            if identifier(left) {
                output.push_str(&format!("{left} = {};\n", right.trim()));
                continue;
            }
        }

        return Err(format!(
            "Line {number}: unsupported instruction: {line}"
        ));
    }

    if active_function.is_some() {
        return Err("Missing end for function".into());
    }

    if !blocks.is_empty() {
        return Err("Unclosed block".into());
    }

    Ok(output)
}

pub fn build(
    input: &str,
    output: &str,
    target: &str,
    opt: u8,
) -> Result<(), String> {
    if opt > 3 {
        return Err("Optimization must be between 0 and 3".into());
    }

    let triple = match target {
        "linux-x64-glibc" => "x86_64-unknown-linux-gnu",
        "linux-arm64-glibc" => "aarch64-unknown-linux-gnu",
        "android-arm64-bionic" => "aarch64-linux-android",
        "android-x64-bionic" => "x86_64-linux-android",
        _ => return Err(format!("Unsupported target: {target}")),
    };

    let source = fs::read_to_string(input)
        .map_err(|e| format!("Cannot read source: {e}"))?;

    let c_code = translate(&source)?;

    let temporary = format!("{output}.anaconda.c");

    fs::write(&temporary, c_code)
        .map_err(|e| format!("Cannot write temporary source: {e}"))?;

    let status = Command::new("clang")
        .arg(format!("--target={triple}"))
        .arg("-std=gnu11")
        .arg(format!("-O{opt}"))
        .arg(&temporary)
        .arg("-o")
        .arg(output)
        .status()
        .map_err(|e| format!("Cannot execute Clang: {e}"))?;

    let _ = fs::remove_file(&temporary);

    if !status.success() {
        return Err(format!(
            "Compilation failed for {target}. Check target linker and sysroot."
        ));
    }

    println!("Generated: {output}");
    Ok(())
}
