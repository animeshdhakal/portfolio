# Decoding RV32I Instructions in Rust

Writing a 32-bit RISC-V (`RV32I`) emulator in Rust is one of the cleanest ways to understand how hardware turns raw machine words into state transitions. Unlike variable-length ISAs such as x86, every base RV32I instruction is exactly 32 bits wide and places its primary register fields at fixed bit positions.

## Fixed Bit Fields Make Decoding Predictable

Across instruction formats (`R`, `I`, `S`, `B`, `U`, `J`), the opcode always sits in bits `[6:0]`, `rd` in `[11:7]`, `rs1` in `[19:15]`, and `rs2` in `[24:20]`.

```rust
pub struct RawInst(pub u32);

impl RawInst {
    pub fn opcode(self) -> u32 { self.0 & 0x7f }
    pub fn rd(self) -> usize   { ((self.0 >> 7) & 0x1f) as usize }
    pub fn funct3(self) -> u32 { (self.0 >> 12) & 0x7 }
    pub fn rs1(self) -> usize  { ((self.0 >> 15) & 0x1f) as usize }
    pub fn rs2(self) -> usize  { ((self.0 >> 20) & 0x1f) as usize }
    pub fn funct7(self) -> u32 { (self.0 >> 25) & 0x7f }
}
```

Notice how `rs1` and `rs2` can be read before you even finish matching `funct3` or `funct7`—which is exactly why hardware decoders in RTL stay small and fast.

## Sign-Extending Immediates

The only subtle part of RV32I decoding is immediate assembly. Branch (`B`-type) and jump (`J`-type) immediates scramble their bits to keep bit 31 as the sign bit everywhere.

In Rust, arithmetic right shifts on `i32` handle sign extension cleanly:

```rust
pub fn imm_i(inst: u32) -> i32 {
    (inst as i32) >> 20
}

pub fn imm_s(inst: u32) -> i32 {
    let raw = ((inst >> 7) & 0x1f) | (((inst >> 25) & 0x7f) << 5);
    ((raw as i32) << 20) >> 20
}
```

## Isolating Memory Behind a Bus Trait

Instead of giving the CPU direct access to a flat `Vec<u8>`, routing loads and stores through a `Bus` trait lets you plug in RAM, memory-mapped UART, or timers without touching the core execution loop:

- `read32(addr)` / `write32(addr, val)` return `Result<_, Trap>`
- Misaligned accesses and unmapped addresses naturally surface as synchronous CPU traps
- Register `x0` is hardwired to zero by ignoring writes when `rd == 0`
