BITS 64

struc shared_memory
    .enabled: resb 1
    .pad: resb 7
    .old: resq 1
    .time: resq 1
endstruc

data:
    push rbx
    sub rsp, 0x38

    movabs rbx, 0x1151721933
    test [rbx + shared_memory.enabled], 1
    jz .return

    movsd xmm1, [rbx + shared_memory.time]

.return:
    mov r11, [rbx + shared_memory.old]
    add r11, 0x67
    add rsp, 0x38
    pop rbx
    jmp r11