use leptos::prelude::*;
use crate::components::terminal::SimpleShell;
use crate::icons::{ArrowUpRightIcon, GithubIcon, LinkedinIcon, MailIcon};

#[component]
pub fn Hero() -> impl IntoView {
    let email = "theanimeshdhakal@gmail.com";

    view! {
        <section class="pt-20 pb-16">
            <div class="max-w-4xl mx-auto px-6 space-y-6">
                <div class="space-y-3">
                    <h1 class="text-3xl sm:text-4xl font-bold tracking-tight text-zinc-900 dark:text-white transition-colors">
                        "Animesh Dhakal"
                    </h1>
                    <p class="text-base font-mono text-cyan-700 dark:text-cyan-400 font-medium transition-colors">
                        "Systems, Embedded & Networking Engineer"
                    </p>
                </div>

                <p class="text-zinc-600 dark:text-zinc-300 text-base sm:text-lg leading-relaxed max-w-2xl font-sans transition-colors">
                    "Undergraduate studying Electronics & Information Engineering at "
                    <span class="text-zinc-900 dark:text-zinc-100 font-medium">"Pulchowk Campus (IOE), Tribhuvan University"</span>
                    ". I love computer networking and low-level systems — building custom wire protocols, high-throughput network brokers, CPU emulators, and embedded firmware."
                </p>

                <div class="flex flex-wrap items-center gap-4 pt-2 text-xs font-mono">
                    <a
                        href=format!("mailto:{email}")
                        class="inline-flex items-center gap-2 px-3.5 py-2 rounded-lg bg-zinc-100 hover:bg-zinc-200 text-zinc-900 border border-zinc-300 dark:bg-zinc-800/80 dark:hover:bg-zinc-700/80 dark:text-zinc-100 dark:border-zinc-700/60 transition-colors shadow-sm dark:shadow-none"
                    >
                        <MailIcon class="w-3.5 h-3.5 text-cyan-600 dark:text-cyan-400" />
                        <span>{email}</span>
                    </a>

                    <a
                        href="https://github.com/animeshdhakal"
                        target="_blank"
                        class="inline-flex items-center gap-1.5 px-3 py-2 rounded-lg text-zinc-600 hover:text-zinc-900 dark:text-zinc-400 dark:hover:text-white transition-colors"
                    >
                        <GithubIcon class="w-3.5 h-3.5" />
                        <span>"github.com/animeshdhakal"</span>
                        <ArrowUpRightIcon class="w-3 h-3 text-zinc-400 dark:text-zinc-500" />
                    </a>

                    <a
                        href="https://linkedin.com/in/animeshdhakal"
                        target="_blank"
                        class="inline-flex items-center gap-1.5 px-3 py-2 rounded-lg text-zinc-600 hover:text-zinc-900 dark:text-zinc-400 dark:hover:text-white transition-colors"
                    >
                        <LinkedinIcon class="w-3.5 h-3.5" />
                        <span>"LinkedIn"</span>
                        <ArrowUpRightIcon class="w-3 h-3 text-zinc-400 dark:text-zinc-500" />
                    </a>
                </div>

                <SimpleShell />
            </div>
        </section>
    }
}
