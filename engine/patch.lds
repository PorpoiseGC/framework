ENTRY(game_patch)
SECTIONS { . = PATCH_AT; .patch : { KEEP(*(.entry)) *(.text .text.* .gnu.linkonce.t.*) . = ALIGN(8); *(.rodata .rodata.* .sdata2 .sdata2.* .gnu.linkonce.r.*) . = ALIGN(8); *(.data .data.* .sdata .sdata.*) . = ALIGN(8); *(.bss .bss.* .sbss .sbss.* COMMON) . = ALIGN(32); }
  .startup : { *(.ctors .ctors.* .init_array .init_array.*) }
  /DISCARD/ : { *(.eh_frame .eh_frame.* .comment .gcc_except_table .gcc_except_table.* .gnu.attributes .fini_array* .dtors*) } }
