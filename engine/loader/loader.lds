SECTIONS { . = 0x80001900; .all : { *(.first) *(.text .text.*) *(.rodata .rodata.* .data .data.* .sdata .sdata.* .bss .bss.* .sbss .sbss.* COMMON) . = ALIGN(32); }
  /DISCARD/ : { *(.comment .eh_frame .gnu.attributes) } }
ASSERT(SIZEOF(.all) < 0x1000, "The loader must leave room for its stack")
