# Anaconda Alpha.4 bootstrap

## Requirements
- Rust toolchain
- NASM or GNU binutils
- Linux x86-64 host

Fedora:
    sudo dnf install nasm binutils

Build compiler:
    cargo build --release

Compile:
    cargo run --release -- build examples/hello.ana -o hello --target linux-x64 --asm nasm

Run:
    ./hello

GAS:
    cargo run --release -- build examples/hello.ana -o hello --target linux-x64 --asm gas

Assembly only:
    cargo run --release -- asm examples/hello.ana -o hello.asm --asm nasm

This bootstrap emits libc-free x86-64 Linux assembly and links with ld -nostdlib.
ARM64, full Android packaging, complete standard library, control-flow constructs,
general functions, and reference-counted runtime are not implemented yet.

### Thanks to ChatGPT
**Writed by ChatGPT**
*Verision:*
~~Alpha 2.0~~
**4.0**
