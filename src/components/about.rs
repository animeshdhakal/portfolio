use leptos::prelude::*;

#[component]
pub fn About() -> impl IntoView {
    let education = vec![
        ("B.E. Electronics, Communication & Information", "Pulchowk Campus (IOE), TU", "2024 — Present"),
        ("High School (+2 Science)", "Valmiki Shiksha Sadan", "2022 — 2024"),
        ("Secondary Education Exam (SEE)", "Gyan Jyoti English School", "2022"),
    ];

    view! {
        <section id="about" class="py-14 border-t border-zinc-200 dark:border-zinc-800/60 transition-colors">
            <div class="max-w-4xl mx-auto px-6 space-y-6">
                <h2 class="text-lg font-mono font-semibold text-zinc-900 dark:text-zinc-100 flex items-center gap-2 transition-colors">
                    <span class="text-cyan-600 dark:text-cyan-400 font-bold">"01."</span>
                    "About & Education"
                </h2>

                <div class="space-y-4 text-sm text-zinc-600 dark:text-zinc-300 leading-relaxed max-w-2xl transition-colors">
                    <p>
                        "I have a deep passion for computer networking and the intersection of hardware and systems software. My work ranges from designing custom wire protocols and high-throughput asynchronous servers (Netty, Rust, POSIX sockets) to building bare-metal firmware (FreeRTOS, ESP32) and writing micro-architecture emulators (RISC-V, MOS 6502)."
                    </p>
                </div>

                <div class="mt-6 pt-4 space-y-3">
                    <h3 class="text-xs font-mono uppercase tracking-wider text-zinc-500">"Education Timeline"</h3>
                    <div class="divide-y divide-zinc-200 dark:divide-zinc-800/60 font-mono text-xs transition-colors">
                        {education
                            .into_iter()
                            .map(|(degree, school, period)| {
                                view! {
                                    <div class="py-3 flex flex-col sm:flex-row sm:items-center justify-between gap-1">
                                        <div>
                                            <span class="text-zinc-800 dark:text-zinc-200 font-medium transition-colors">{degree}</span>
                                            <span class="text-zinc-500 block sm:inline sm:before:content-['•'] sm:before:mx-2">{school}</span>
                                        </div>
                                        <span class="text-zinc-500 text-[11px] shrink-0">{period}</span>
                                    </div>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>
            </div>
        </section>
    }
}
