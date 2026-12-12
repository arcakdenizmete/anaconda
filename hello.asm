default rel
global _start
section .text
_start:
    lea rsi, [rel an_string_0]
    mov rdx, 29
    mov rdi, 1
    mov rax, 1
    syscall
    xor rax, rax
    mov rax, 0
    mov rdi, rax
    mov rax, 60
    syscall
    xor rdi, rdi
    mov rax, 60
    syscall
section .data
an_string_0: db 72, 101, 108, 108, 111, 32, 102, 114, 111, 109, 32, 65, 110, 97, 99, 111, 110, 100, 97, 32, 65, 108, 112, 104, 97, 46, 52, 33, 10
