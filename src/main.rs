mod compiler;
mod backend;
mod stdlib;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "anaconda", version = "1.0.0")]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    Build {
        input: String,
        #[arg(short, long, default_value = "a.out")]
        output: String,
        #[arg(long, default_value = "linux-x64-glibc")]
        target: String,
        #[arg(short = 'O', default_value = "2")]
        opt: u8,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Cmd::Build { input, output, target, opt } => {
            if let Err(e) = compiler::build(&input, &output, &target, opt) {
                eprintln!("Anaconda: {e}");
                std::process::exit(1);
            }
        }
    }
}
