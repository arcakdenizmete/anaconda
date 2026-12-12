pub const MODULES: &[&str] = &[
    "io", "fs", "net", "sys", "mem", "thr",
    "col", "str", "math", "time", "proc", "json", "rand",
];

pub fn is_stdlib_module(name: &str) -> bool {
    MODULES.contains(&name)
}

pub fn validate_import(name: &str) -> Result<(), String> {
    if is_stdlib_module(name) {
        Ok(())
    } else {
        Err(format!("Unknown standard library module: {name}"))
    }
}
