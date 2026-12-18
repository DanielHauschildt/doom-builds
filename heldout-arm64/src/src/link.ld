ENTRY(_start)
SECTIONS
{
  . = 0x40080000;
  .text : { KEEP(*(.text.boot)) *(.text*) }
  . = ALIGN(4096);
  .rodata : { *(.rodata*) }
  . = ALIGN(4096);
  .data : { *(.data*) }
  . = ALIGN(4096);
  .wad : { *(.wad) }
  . = ALIGN(4096);
  __image_end = .;
  .bss (NOLOAD) : { __bss_start = .; *(.bss*) *(COMMON) . = ALIGN(16); __bss_end = .; }
  . = ALIGN(4096);
  __heap_start = .;
  __image_size = __bss_end - _start;
  /DISCARD/ : { *(.comment) *(.note*) }
}
