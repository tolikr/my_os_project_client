OUTPUT_ARCH(riscv)
ENTRY(_start)

SECTIONS {
    /* Базовый виртуальный адрес, куда ядро замапит эту программу */
    . = 0x1000; 

    .text : {
        *(.text._start) /* Гарантируем, что точка входа будет самой первой */
        *(.text .text.*)
    }

    .rodata : { *(.rodata .rodata.*) }
    .data   : { *(.data .data.*) }
    .bss    : { *(.bss .bss.*) }

    /DISCARD/ : {
        *(.eh_frame)
        *(.comment)
    }
}