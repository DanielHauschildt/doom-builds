; ===========================================================================
; r_sky.asm - sky (spec 09 §6.3)
; ===========================================================================
section .text

; R_InitSkyMap - texture top 100 units above the eye; flat F_SKY1
FUNC R_InitSkyMap
    mov dword [skytexturemid], 100*FRACUNIT
    ccall R_FlatNumForName, rsk_s_sky
    mov [skyflatnum], eax
    ret

section .data
rsk_s_sky: db "F_SKY1", 0
align 4
GLOBAL_DATA skyflatnum
    dd 0
GLOBAL_DATA skytexture
    dd 0
GLOBAL_DATA skytexturemid
    dd 100*FRACUNIT
section .text
