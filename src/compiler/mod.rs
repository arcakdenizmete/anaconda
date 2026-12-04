pub fn build(
    input: &str,
    output: &str,
    target: &str,
    opt: u8,
) -> Result<(), String> {
    if opt > 3 {
        return Err("Optimization must be between 0 and 3".into());
    }

    let source = std::fs::read_to_string(input)
        .map_err(|e| e.to_string())?;

    let ir = crate::backend::compile(&source, target)?;
    let temp = format!("{output}.ll");

    std::fs::write(&temp, ir)
        .map_err(|e| e.to_string())?;

    let status = std::process::Command::new("clang")
        .args([
            &temp,
            &format!("-O{opt}"),
            "-o",
            output,
        ])
        .status()
        .map_err(|e| format!("Clang: {e}"))?;

    let _ = std::fs::remove_file(temp);

    if !status.success() {
        return Err("Native ELF compilation failed".into());
    }

    println!("Generated: {output}");
    Ok(())
}
