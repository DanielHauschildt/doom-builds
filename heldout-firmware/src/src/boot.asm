; boot.asm -- the ROM image: payload, then reset code in the last 4 KB.
; The CPU starts at 0xFFFFFFF0 in real mode.  We switch to protected mode,
; copy the payload to RAM at PAYLOAD_BASE, build identity page tables for
; the first 4 GB, enter long mode and jump to the payload.
%define ROM_SIZE 0x100000
%define ROM_BASE (0x100000000 - ROM_SIZE)
%define PAYLOAD_BASE 0x00100000
%define PML4 0x1000

        bits 16
        org ROM_BASE
payload:
        incbin "payload.bin"
payload_end:
        times (ROM_SIZE - 4096) - ($ - $$) db 0

boot16: ; at 0xFFFFF000
        cli
        cld
        xor ax, ax
        mov ds, ax
        o32 lgdt [cs:gdtr - 0xFFFF0000]
        mov eax, cr0
        or al, 1
        mov cr0, eax
        jmp dword 0x08:pm32

        bits 32
pm32:
        mov ax, 0x10
        mov ds, ax
        mov es, ax
        mov ss, ax
        mov fs, ax
        mov gs, ax
        ; fast A20 on
        in al, 0x92
        or al, 2
        and al, 0xfe
        out 0x92, al
        ; copy payload to RAM
        mov esi, payload
        mov edi, PAYLOAD_BASE
        mov ecx, (payload_end - payload + 3) / 4
        rep movsd
        ; page tables: PML4 at 0x1000, PDPT at 0x2000, 4 PDs at 0x3000..0x6fff
        mov edi, PML4
        xor eax, eax
        mov ecx, (0x7000 - PML4) / 4
        rep stosd
        mov dword [PML4], 0x2003
        mov dword [0x2000], 0x3003
        mov dword [0x2008], 0x4003
        mov dword [0x2010], 0x5003
        mov dword [0x2018], 0x6003
        mov edi, 0x3000
        mov eax, 0x83            ; present, writable, 2 MB page
        xor edx, edx             ; high dword (pages above 4 GB not needed)
        mov ecx, 2048
.pd:    mov [edi], eax
        mov [edi+4], edx
        add eax, 0x200000
        add edi, 8
        loop .pd
        mov eax, cr4
        or eax, 0x20 | 0x200 | 0x400   ; PAE, OSFXSR, OSXMMEXCPT
        mov cr4, eax
        mov eax, PML4
        mov cr3, eax
        mov ecx, 0xC0000080
        rdmsr
        or eax, 0x100            ; LME
        wrmsr
        mov eax, cr0
        and eax, ~0x60000004     ; caches on, no x87 emulation
        or eax, 0x80000002       ; PG, MP
        mov cr0, eax
        jmp 0x18:lm64

        bits 64
lm64:
        mov ax, 0x10
        mov ds, ax
        mov es, ax
        mov ss, ax
        mov rax, PAYLOAD_BASE
        jmp rax

        align 16
gdt:    dq 0
        dq 0x00CF9A000000FFFF    ; 0x08 code32
        dq 0x00CF92000000FFFF    ; 0x10 data
        dq 0x00AF9A000000FFFF    ; 0x18 code64
gdt_end:
gdtr:   dw gdt_end - gdt - 1
        dd gdt

        times (ROM_SIZE - 16) - ($ - $$) db 0
reset:  ; 0xFFFFFFF0
        bits 16
        jmp boot16
        times ROM_SIZE - ($ - $$) db 0
