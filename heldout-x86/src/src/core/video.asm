; video.asm - screen buffers. screens[0] is what I_FinishUpdate shows.
section .data
align 4
GLOBAL_DATA screens
    dd screenbuf0, screenbuf1, screenbuf2, screenbuf3, screenbuf4
section .bss
alignb 16
screenbuf0: resb 64000
screenbuf1: resb 64000
screenbuf2: resb 64000
screenbuf3: resb 64000
screenbuf4: resb 64000
section .text
