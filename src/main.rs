mod compiler;

use std::{env, process};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() || args[0] == "--help" {
        println!("Anaconda Alpha.4");
        println!("anaconda build <file.ana> -o <output> --target linux-x64 --asm nasm|gas");
        println!("anaconda asm <file.ana> -o <output.asm> --asm nasm|gas");
        return;
    }

    if args[0] == "version" {
        println!("Anaconda 1.0.0-alpha.4");
        return;
    }

    if args.len() < 2 {
        eprintln!("Missing source file.");
        process::exit(2);
    }

    let get = |flag: &str, default: &str| -> String {
        args.windows(2)
            .find(|x| x[0] == flag)
            .map(|x| x[1].clone())
            .unwrap_or(default.into())
    };

    let output = get("-o", "a.out");
    let target = get("--target", "linux-x64");
    let asm = get("--asm", "nasm");

    if !["linux-x64", "android-x64"].contains(&target.as_str()) {
        eprintln!("Target not implemented: {target}");
        process::exit(2);
    }

    if !["nasm", "gas"].contains(&asm.as_str()) {
        eprintln!("Unknown assembler: {asm}");
        process::exit(2);
    }

    let link = args[0] == "build";

    if let Err(e) =
        compiler::compile_file(&args[1], &output, &target, &asm, link)
    {
        eprintln!("Compiler error: {e}");
        process::exit(1);
    }
}
