# From Real Mode to Paging and Interrupts on x86

Building **animesh-os** from scratch forces you to confront everything an operating system normally hides behind `main()`. Before a C kernel can allocate pages or respond to a keyboard press, the CPU has to transition from 16-bit real mode into 32-bit protected mode with working segmentation, interrupts, and virtual memory.

## Booting into Protected Mode

The BIOS loads the first 512-byte sector at `0x7C00` in 16-bit real mode. To run 32-bit C code:

1. Enable the **A20 line** so addresses above 1 MiB do not wrap around.
2. Load a flat **Global Descriptor Table (GDT)** with kernel code and data segments spanning `0x00000000`–`0xFFFFFFFF`.
3. Set bit 0 (`PE`) in `CR0` and perform a far jump to flush the instruction pipeline into 32-bit code.

> Even in a paging-based kernel, x86 still requires a valid GDT. Flat segments keep segmentation out of the way so paging handles isolation.

## Wiring the Interrupt Descriptor Table

Without an **IDT**, any timer tick or division-by-zero triple-faults the CPU. Each entry maps an interrupt vector to a small assembly stub that saves general-purpose registers and forwards a pointer to the C handler:

```c
struct interrupt_frame {
    uint32_t ds;
    uint32_t edi, esi, ebp, esp, ebx, edx, ecx, eax;
    uint32_t int_no, err_code;
    uint32_t eip, cs, eflags, useresp, ss;
};
```

Remapping the legacy 8259 PIC (`IRQ 0..15` to vectors `32..47`) keeps hardware interrupts from colliding with CPU exception vectors `0..31`.

## Two-Level Page Tables

With 32-bit non-PAE paging, a 4 GiB address space splits into a 1024-entry **Page Directory** pointing to 1024-entry **Page Tables**, each mapping 4 KiB pages. Identity-mapping the first few megabytes alongside a higher-half kernel mapping prevents an immediate page fault the moment `CR0.PG` is enabled.
