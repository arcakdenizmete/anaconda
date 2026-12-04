pub fn compile(source: &str, target: &str) -> Result<String, String> {
    let triple = match target {
        "linux-x64-glibc" => "x86_64-unknown-linux-gnu",
        "linux-arm64-glibc" => "aarch64-unknown-linux-gnu",
        "android-arm64-bionic" => "aarch64-linux-android",
        "android-x64-bionic" => "x86_64-linux-android",
        _ => return Err("Unsupported target".into()),
    };

    if !source.contains("func main() -> i32:") {
        return Err("Missing main function".into());
    }

    let _ = triple;

    Err("Native backend not implemented yet; refusing to generate a fake ELF".into())
}
