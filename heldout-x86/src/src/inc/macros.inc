; ===========================================================================
; macros.inc - coding conventions helpers
;
; Calling convention (everywhere): cdecl. Arguments pushed right to left,
; caller pops them. Return value in eax (64-bit: edx:eax). Callee preserves
; ebx, esi, edi, ebp; eax, ecx, edx may be clobbered. Direction flag clear.
; Function names and argument order follow the original Doom C source.
; ===========================================================================

; Define a global function. Also records HAVE_<name> so that stubs
; (src/stubs/*.inc, included last) are skipped for implemented functions.
%macro FUNC 1
%1:
%xdefine HAVE_%1 1
%endmacro

; Define a global data label and record HAVE_<name> as well.
%macro GLOBAL_DATA 1
%1:
%xdefine HAVE_%1 1
%endmacro

; Placeholder for a function that is not implemented yet: returns 0.
%macro STUB 1
%ifndef HAVE_%1
%1:
    xor eax, eax
    ret
%xdefine HAVE_%1 1
%endif
%endmacro

; Placeholder for a data word that is not defined yet.
%macro STUBDATA 1-2 0
%ifndef HAVE_%1
section .data
align 4
%1: dd %2
section .text
%xdefine HAVE_%1 1
%endif
%endmacro

; ccall func, arg1, arg2, ...   (pushes args right to left, calls, pops)
%macro ccall 1-*
%rep %0-1
%rotate -1
    push %1
%endrep
%rotate -1
    call %1
%if %0 > 1
    add esp, 4*(%0-1)
%endif
%endmacro

; Standard frame: PROLOGUE nlocalbytes  /  EPILOGUE
; Arguments: [ebp+8], [ebp+12], ...   Locals: [ebp-4], ...
; Saves ebx, esi, edi below the locals.
%macro PROLOGUE 0-1 0
    push ebp
    mov ebp, esp
%if %1 > 0
    sub esp, %1
%endif
    push ebx
    push esi
    push edi
%endmacro

%macro EPILOGUE 0
    pop edi
    pop esi
    pop ebx
    mov esp, ebp
    pop ebp
    ret
%endmacro

; debug print of a literal string to the serial port: DBG "text"
%macro DBG 1+
[section .data]
%%s: db %1, 10, 0
__SECT__
    pushad
    push %%s
    call I_Print
    add esp, 4
    popad
%endmacro

; Placeholder storage for a global owned by another module that is not
; written yet: STUBBSS name, bytes   (zeroed, in .bss)
%macro STUBBSS 2
%ifndef HAVE_%1
[section .bss]
alignb 4
%1: resb %2
__SECT__
%xdefine HAVE_%1 1
%endif
%endmacro
