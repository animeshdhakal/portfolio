use leptos::prelude::*;
use crate::icons::{CheckIcon, CopyIcon, GithubIcon, LinkedinIcon, MailIcon};

#[component]
pub fn Contact() -> impl IntoView {
    let copied = RwSignal::new(false);
    let email = "theanimeshdhakal@gmail.com";

    let copy_handler = move |_| {
        if let Some(window) = web_sys::window() {
            let nav = window.navigator();
            let clip = nav.clipboard();
            let _ = clip.write_text(email);
            copied.set(true);
        }
    };

    view! {
        <section id="contact" class="py-16 border-t border-zinc-200 dark:border-zinc-800/60 transition-colors">
            <div class="max-w-4xl mx-auto px-6 space-y-6">
                <h2 class="text-lg font-mono font-semibold text-zinc-900 dark:text-zinc-100 flex items-center gap-2 transition-colors">
                    <span class="text-cyan-600 dark:text-cyan-400 font-bold">"05."</span>
                    "Get in Touch"
                </h2>

                <p class="text-sm text-zinc-600 dark:text-zinc-400 leading-relaxed max-w-xl transition-colors">
                    "Feel free to reach out for systems & networking engineering opportunities, collaborations on custom protocols or firmware, or just to chat about computer architecture."
                </p>

                <div class="flex flex-wrap items-center gap-3 pt-2 font-mono text-xs">
                    <a
                        href=format!("mailto:{email}")
                        class="inline-flex items-center gap-2 px-4 py-2.5 rounded-lg bg-cyan-600 hover:bg-cyan-500 text-white dark:bg-cyan-500 dark:hover:bg-cyan-400 dark:text-zinc-950 font-semibold transition-colors shadow-sm"
                    >
                        <MailIcon class="w-4 h-4" />
                        <span>"Send Email"</span>
                    </a>

                    <button
                        on:click=copy_handler
                        class="inline-flex items-center gap-2 px-3.5 py-2.5 rounded-lg bg-white dark:bg-zinc-900 border border-zinc-200 dark:border-zinc-800 text-zinc-700 dark:text-zinc-300 hover:text-zinc-950 dark:hover:text-white hover:border-zinc-400 dark:hover:border-zinc-700 transition-colors shadow-sm dark:shadow-none"
                    >
                        {move || {
                            if copied.get() {
                                view! {
                                    <CheckIcon class="w-3.5 h-3.5 text-emerald-600 dark:text-emerald-400" />
                                    <span class="text-emerald-600 dark:text-emerald-400">"Copied to clipboard"</span>
                                }.into_any()
                            } else {
                                view! {
                                    <CopyIcon class="w-3.5 h-3.5 text-zinc-400 dark:text-zinc-500" />
                                    <span>{email}</span>
                                }.into_any()
                            }
                        }}
                    </button>

                    <a
                        href="https://github.com/animeshdhakal"
                        target="_blank"
                        class="inline-flex items-center gap-1.5 px-3.5 py-2.5 rounded-lg bg-white dark:bg-zinc-900 border border-zinc-200 dark:border-zinc-800 text-zinc-700 dark:text-zinc-300 hover:text-zinc-950 dark:hover:text-white hover:border-zinc-400 dark:hover:border-zinc-700 transition-colors shadow-sm dark:shadow-none"
                    >
                        <GithubIcon class="w-3.5 h-3.5" />
                        <span>"GitHub"</span>
                    </a>

                    <a
                        href="https://linkedin.com/in/animeshdhakal"
                        target="_blank"
                        class="inline-flex items-center gap-1.5 px-3.5 py-2.5 rounded-lg bg-white dark:bg-zinc-900 border border-zinc-200 dark:border-zinc-800 text-zinc-700 dark:text-zinc-300 hover:text-zinc-950 dark:hover:text-white hover:border-zinc-400 dark:hover:border-zinc-700 transition-colors shadow-sm dark:shadow-none"
                    >
                        <LinkedinIcon class="w-3.5 h-3.5" />
                        <span>"LinkedIn"</span>
                    </a>
                </div>

                // Clean minimal footer
                <div class="pt-12 mt-12 border-t border-zinc-200 dark:border-zinc-800/40 flex flex-col sm:flex-row items-center justify-between gap-3 text-xs font-mono text-zinc-500 transition-colors">
                    <p>"© 2026 Animesh Dhakal • Lalitpur / Kathmandu, Nepal"</p>
                    <p>"Rust • Leptos WebAssembly"</p>
                </div>
            </div>
        </section>
    }
}
