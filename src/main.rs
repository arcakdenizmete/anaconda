mod compiler;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "anaconda", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Build {
        input: String,
        #[arg(short, long, default_value = "a.out")]
        output: String,
        #[arg(long, default_value = "linux-x64-glibc")]
        target: String,
        #[arg(short = 'O', default_value_t = 2)]
        opt: u8,
    },
}

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Command::Build { input, output, target, opt } => {
            compiler::build(&input, &output, &target, opt)
        }
    };

    if let Err(error) = result {
        eprintln!("Anaconda error: {error}");
        std::process::exit(1);
    }
}
