#![allow(dead_code)]

use leptos::prelude::*;
use crate::icons::{RotateCcwIcon, SkipForwardIcon, SparklesIcon};

#[derive(Clone, Debug, PartialEq)]
pub struct Instruction {
    pub raw: &'static str,
    pub op: &'static str,
    pub rd: usize,
    pub rs1: usize,
    pub rs2: usize,
    pub imm: i32,
    pub comment: &'static str,
}

#[derive(Clone, PartialEq)]
pub struct Preset {
    pub name: &'static str,
    pub description: &'static str,
    pub instructions: Vec<Instruction>,
}

pub fn get_presets() -> Vec<Preset> {
    vec![
        Preset {
            name: "Fibonacci Sequence",
            description: "Generates iterative Fibonacci terms in registers x1, x2, and x3.",
            instructions: vec![
                Instruction { raw: "ADDI x1, x0, 0", op: "ADDI", rd: 1, rs1: 0, rs2: 0, imm: 0, comment: "F(0) = 0" },
                Instruction { raw: "ADDI x2, x0, 1", op: "ADDI", rd: 2, rs1: 0, rs2: 0, imm: 1, comment: "F(1) = 1" },
                Instruction { raw: "ADD  x3, x1, x2", op: "ADD", rd: 3, rs1: 1, rs2: 2, imm: 0, comment: "F(2) = 0 + 1 = 1" },
                Instruction { raw: "ADDI x1, x2, 0", op: "ADDI", rd: 1, rs1: 2, rs2: 0, imm: 0, comment: "Shift x1 <= x2" },
                Instruction { raw: "ADDI x2, x3, 0", op: "ADDI", rd: 2, rs1: 3, rs2: 0, imm: 0, comment: "Shift x2 <= x3" },
                Instruction { raw: "ADD  x3, x1, x2", op: "ADD", rd: 3, rs1: 1, rs2: 2, imm: 0, comment: "F(3) = 1 + 1 = 2" },
                Instruction { raw: "ADDI x1, x2, 0", op: "ADDI", rd: 1, rs1: 2, rs2: 0, imm: 0, comment: "Shift x1 <= x2" },
                Instruction { raw: "ADDI x2, x3, 0", op: "ADDI", rd: 2, rs1: 3, rs2: 0, imm: 0, comment: "Shift x2 <= x3" },
                Instruction { raw: "ADD  x3, x1, x2", op: "ADD", rd: 3, rs1: 1, rs2: 2, imm: 0, comment: "F(4) = 1 + 2 = 3" },
            ],
        },
        Preset {
            name: "Bitwise Logic & Masking",
            description: "Demonstrates XOR, ANDI and SLLI bitwise operations.",
            instructions: vec![
                Instruction { raw: "ADDI x1, x0, 15", op: "ADDI", rd: 1, rs1: 0, rs2: 0, imm: 15, comment: "x1 = 0x0F (15)" },
                Instruction { raw: "ADDI x2, x0, 240", op: "ADDI", rd: 2, rs1: 0, rs2: 0, imm: 240, comment: "x2 = 0xF0 (240)" },
                Instruction { raw: "XOR  x3, x1, x2", op: "XOR", rd: 3, rs1: 1, rs2: 2, imm: 0, comment: "x3 = x1 ^ x2 (0xFF)" },
                Instruction { raw: "ANDI x4, x3, 7", op: "ANDI", rd: 4, rs1: 3, rs2: 0, imm: 7, comment: "x4 = x3 & 0x07 (7)" },
                Instruction { raw: "SLLI x5, x4, 2", op: "SLLI", rd: 5, rs1: 4, rs2: 0, imm: 2, comment: "x5 = 7 << 2 (28)" },
            ],
        },
        Preset {
            name: "Arithmetic Accumulator",
            description: "Immediate addition and shift scaling.",
            instructions: vec![
                Instruction { raw: "ADDI x1, x0, 12", op: "ADDI", rd: 1, rs1: 0, rs2: 0, imm: 12, comment: "Initialize base value = 12" },
                Instruction { raw: "ADDI x2, x0, 38", op: "ADDI", rd: 2, rs1: 0, rs2: 0, imm: 38, comment: "Initialize addend = 38" },
                Instruction { raw: "ADD  x3, x1, x2", op: "ADD", rd: 3, rs1: 1, rs2: 2, imm: 0, comment: "Sum = 12 + 38 = 50" },
                Instruction { raw: "ADDI x4, x3, -8", op: "ADDI", rd: 4, rs1: 3, rs2: 0, imm: -8, comment: "Offset = 50 - 8 = 42" },
                Instruction { raw: "SLLI x5, x4, 1", op: "SLLI", rd: 5, rs1: 4, rs2: 0, imm: 1, comment: "Multiply by 2 = 84" },
            ],
        },
    ]
}

fn step_cpu(
    selected_idx: RwSignal<usize>,
    pc: RwSignal<usize>,
    clock_cycles: RwSignal<usize>,
    registers: RwSignal<[i32; 8]>,
    last_changed: RwSignal<Option<usize>>,
) {
    let presets = get_presets();
    let current_pc = pc.get_untracked();
    let cur_p = &presets[selected_idx.get_untracked()];
    if current_pc >= cur_p.instructions.len() {
        return;
    }

    let inst = &cur_p.instructions[current_pc];
    let mut regs = registers.get_untracked();

    match inst.op {
        "ADDI" => {
            if inst.rd != 0 {
                regs[inst.rd] = regs[inst.rs1].wrapping_add(inst.imm);
                last_changed.set(Some(inst.rd));
            }
        }
        "ADD" => {
            if inst.rd != 0 {
                regs[inst.rd] = regs[inst.rs1].wrapping_add(regs[inst.rs2]);
                last_changed.set(Some(inst.rd));
            }
        }
        "XOR" => {
            if inst.rd != 0 {
                regs[inst.rd] = regs[inst.rs1] ^ regs[inst.rs2];
                last_changed.set(Some(inst.rd));
            }
        }
        "ANDI" => {
            if inst.rd != 0 {
                regs[inst.rd] = regs[inst.rs1] & inst.imm;
                last_changed.set(Some(inst.rd));
            }
        }
        "SLLI" => {
            if inst.rd != 0 {
                regs[inst.rd] = regs[inst.rs1].wrapping_shl(inst.imm as u32);
                last_changed.set(Some(inst.rd));
            }
        }
        _ => {}
    }

    regs[0] = 0;
    registers.set(regs);
    pc.set(current_pc + 1);
    let next_cycles = clock_cycles.get_untracked() + 1;
    clock_cycles.set(next_cycles);
}

fn reset_cpu(
    selected_idx: RwSignal<usize>,
    pc: RwSignal<usize>,
    clock_cycles: RwSignal<usize>,
    registers: RwSignal<[i32; 8]>,
    last_changed: RwSignal<Option<usize>>,
    idx: Option<usize>,
) {
    if let Some(i) = idx {
        selected_idx.set(i);
    }
    pc.set(0);
    clock_cycles.set(0);
    registers.set([0i32; 8]);
    last_changed.set(None);
}

#[component]
pub fn RiscvSimulator() -> impl IntoView {
    let presets = StoredValue::new(get_presets());
    let selected_idx = RwSignal::new(0usize);
    let pc = RwSignal::new(0usize);
    let clock_cycles = RwSignal::new(0usize);
    let registers = RwSignal::new([0i32; 8]);
    let last_changed = RwSignal::new(None::<usize>);

    let total_instructions = move || presets.with_value(|ps| ps[selected_idx.get()].instructions.len());

    view! {
        <section
            id="simulator"
            class="py-20 relative z-10 border-t border-slate-800/80"
        >
            <div class="max-w-6xl mx-auto px-4 sm:px-6">
                // Header
                <div class="mb-10">
                    <div class="font-mono text-xs text-cyan-400 mb-1 uppercase tracking-widest">
                        "04 // Micro-Architecture"
                    </div>
                    <h2 class="text-3xl sm:text-4xl font-bold text-white tracking-tight flex items-center gap-2">
                        "RISC-V (RV32I) Simulator"
                        <span class="text-xs font-mono px-2 py-0.5 rounded bg-emerald-500/10 text-emerald-400 border border-emerald-500/20 font-normal">
                            "Native Rust Engine"
                        </span>
                    </h2>
                    <p class="text-slate-400 text-sm mt-2 max-w-2xl">
                        "Live 32-bit register file and pipeline simulation running via compiled WebAssembly."
                    </p>
                </div>

                // Presets Bar
                <div class="flex flex-wrap items-center gap-2 mb-6">
                    <span class="text-xs font-mono text-slate-500 flex items-center gap-1">
                        <SparklesIcon class="w-3 h-3 text-cyan-400" />
                        "Preset:"
                    </span>
                    {move || {
                        let sel = selected_idx.get();
                        presets.with_value(|ps| {
                            ps.iter()
                                .enumerate()
                                .map(|(i, p)| {
                                    let is_sel = sel == i;
                                    let class = if is_sel {
                                        "px-3 py-1.5 rounded-xl font-mono text-xs bg-cyan-500/15 border border-cyan-500/30 text-cyan-300 font-semibold"
                                    } else {
                                        "px-3 py-1.5 rounded-xl font-mono text-xs bg-[#0d121c] border border-slate-800 text-slate-400 hover:text-white"
                                    };
                                    view! {
                                        <button
                                            on:click=move |_| reset_cpu(selected_idx, pc, clock_cycles, registers, last_changed, Some(i))
                                            class=class
                                        >
                                            {p.name}
                                        </button>
                                    }
                                })
                                .collect_view()
                        })
                    }}
                </div>

                // Simulator Window
                <div class="rounded-2xl bg-[#090d14] border border-slate-800 shadow-2xl overflow-hidden font-mono text-xs">
                    // Controls Top Bar
                    <div class="px-4 py-3 bg-[#0e131d] border-b border-slate-800 flex flex-wrap items-center justify-between gap-3">
                        <div class="flex items-center gap-3">
                            <div class="flex items-center gap-1.5">
                                <div class="w-3 h-3 rounded-full bg-red-500/70"></div>
                                <div class="w-3 h-3 rounded-full bg-amber-500/70"></div>
                                <div class="w-3 h-3 rounded-full bg-emerald-500/70"></div>
                            </div>
                            <span class="text-slate-400 text-xs">"RV32I Core: 0x00000000"</span>
                        </div>

                        <div class="flex items-center gap-2">
                            <button
                                on:click=move |_| step_cpu(selected_idx, pc, clock_cycles, registers, last_changed)
                                disabled={move || pc.get() >= total_instructions()}
                                class="px-3 py-1 rounded-lg bg-cyan-500/15 hover:bg-cyan-500/25 border border-cyan-500/30 text-cyan-300 flex items-center gap-1.5 transition-colors disabled:opacity-40 disabled:cursor-not-allowed"
                            >
                                <SkipForwardIcon class="w-3 h-3" />
                                <span>"Step Clock"</span>
                            </button>

                            <button
                                on:click=move |_| reset_cpu(selected_idx, pc, clock_cycles, registers, last_changed, None)
                                class="px-2.5 py-1 rounded-lg bg-slate-800/80 hover:bg-slate-700 text-slate-300 flex items-center gap-1.5 transition-colors"
                            >
                                <RotateCcwIcon class="w-3 h-3" />
                                <span>"Reset"</span>
                            </button>

                            <span class="text-slate-500 ml-2">
                                "Cycles: "
                                <span class="text-cyan-400 font-bold">{move || clock_cycles.get()}</span>
                            </span>
                        </div>
                    </div>

                    // Content: Instructions & Register File Grid
                    <div class="grid md:grid-cols-12 divide-y md:divide-y-0 md:divide-x divide-slate-800">
                        // Left: Instruction Stream
                        <div class="md:col-span-7 p-4 space-y-1.5 max-h-[360px] overflow-y-auto bg-black/20">
                            {move || {
                                let cur_pc = pc.get();
                                let sel = selected_idx.get();
                                presets.with_value(|ps| {
                                    ps[sel]
                                        .instructions
                                        .iter()
                                        .enumerate()
                                        .map(|(idx, inst)| {
                                            let is_active = cur_pc == idx;
                                            let row_class = if is_active {
                                                "flex items-center justify-between p-2 rounded-lg bg-cyan-500/10 border border-cyan-500/30 text-cyan-300"
                                            } else {
                                                "flex items-center justify-between p-2 rounded-lg hover:bg-white/[0.02] text-slate-300"
                                            };
                                            let raw_class = if is_active { "font-bold text-white" } else { "" };
                                            view! {
                                                <div class=row_class>
                                                    <div class="flex items-center gap-3 font-mono">
                                                        <span class="text-slate-600 text-[11px] w-6">{format!("{:02X}", idx * 4)}</span>
                                                        <span class=raw_class>{inst.raw}</span>
                                                    </div>
                                                    <span class="text-[11px] text-slate-500 italic">{inst.comment}</span>
                                                </div>
                                            }
                                        })
                                        .collect_view()
                                })
                            }}
                        </div>

                        // Right: Registers (x0..x7)
                        <div class="md:col-span-5 p-4 bg-[#0c1018]">
                            <div class="text-[11px] text-slate-500 font-semibold mb-3 uppercase tracking-wider">
                                "General Purpose Registers (RV32I)"
                            </div>
                            <div class="grid grid-cols-2 gap-2 font-mono text-xs">
                                {move || {
                                    let regs = registers.get();
                                    let changed = last_changed.get();
                                    (0..8)
                                        .map(|i| {
                                            let val = regs[i];
                                            let is_last = changed == Some(i);
                                            let box_class = if is_last {
                                                "p-2 rounded-lg bg-emerald-500/10 border border-emerald-500/30 flex justify-between items-center transition-colors"
                                            } else {
                                                "p-2 rounded-lg bg-[#111724]/60 border border-slate-800/60 flex justify-between items-center"
                                            };
                                            let val_class = if is_last {
                                                "text-emerald-400 font-bold"
                                            } else {
                                                "text-slate-200"
                                            };
                                            view! {
                                                <div class=box_class>
                                                    <span class="text-slate-400 font-bold">{format!("x{i}")}</span>
                                                    <span class=val_class>{val}</span>
                                                </div>
                                            }
                                        })
                                        .collect_view()
                                }}
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
