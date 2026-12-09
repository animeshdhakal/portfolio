use leptos::html;
use leptos::prelude::*;
use crate::blog::{find_post, BLOG_POSTS};
use crate::components::blog::open_blog_post;
use crate::icons::{CornerDownLeftIcon, TerminalIcon, TrashIcon};

#[derive(Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    pub cmd: String,
    pub output: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShellAction {
    Append(String),
    Clear,
    OpenBlog(&'static str),
}

const COMMANDS: &[&str] = &[
    "help",
    "whoami",
    "intro",
    "about",
    "projects",
    "skills",
    "blog",
    "read",
    "education",
    "contact",
    "neofetch",
    "ls",
    "cat",
    "pwd",
    "echo",
    "clear",
];

const VIRTUAL_FILES: &[&str] = &[
    "intro.txt",
    "about.txt",
    "projects.txt",
    "skills.txt",
    "education.txt",
    "contact.txt",
    "blog/",
];

const INTRO_TEXT: &str = "\
Animesh Dhakal — Systems, Embedded & Networking Engineer
Undergraduate in Electronics & Information Engineering @ Pulchowk Campus (IOE), TU
Focus: custom wire protocols, Netty/Rust async servers, RISC-V/x86 systems, FreeRTOS
Type 'help' or click a command below to explore.";

const ABOUT_TEXT: &str = "\
I enjoy working at the boundary of computer networking, hardware, and systems software:
- Asynchronous servers & custom binary wire framing (Netty, Rust, POSIX sockets)
- Bare-metal firmware & RTOS development (FreeRTOS, ESP32 / ESP8266)
- Computer architecture emulators & hobby kernels (RISC-V RV32I, x86)";

const PROJECTS_TEXT: &str = "\
SELECTED REPOSITORIES:
  riscv-emulator                   [Rust]          32-bit RV32I processor emulator & bus simulation
  animesh-os                       [C / Assembly]  x86 kernel with paging, GDT/IDT & interrupts
  post-quantum-cryptography-fpga   [SystemVerilog] Kyber lattice cryptography RTL synthesis
  SocketIoT                        [Java / Netty]  IoT messaging broker with custom wire framing
  dhakal-lang                      [Rust]          Interpreted language lexer, AST parser & runtime";

const SKILLS_TEXT: &str = "\
TECHNICAL STACK:
  Languages:   Rust, C, C++, SystemVerilog, VHDL, Java, TypeScript, Python
  Systems:     POSIX, Linux Internals, FreeRTOS, ESP32/ESP8266, RISC-V, x86
  Networking:  Netty, Custom Binary Protocols, WebSockets, TCP/UDP, TLS/SSL
  Tooling:     Git, GDB, Valgrind, Wireshark, CMake, Cargo, FPGA";

const EDUCATION_TEXT: &str = "\
EDUCATION:
  2024 — Present  B.E. Electronics, Communication & Information @ Pulchowk Campus (IOE), TU
  2022 — 2024     High School (+2 Science) @ Valmiki Shiksha Sadan
  2022            Secondary Education Exam (SEE) @ Gyan Jyoti English School";

const CONTACT_TEXT: &str = "\
CONTACT:
  Email:     theanimeshdhakal@gmail.com
  GitHub:    https://github.com/animeshdhakal
  LinkedIn:  https://linkedin.com/in/animeshdhakal
  Location:  Lalitpur / Kathmandu, Nepal";

fn format_blog_list() -> String {
    let mut lines = vec!["BLOG & NOTES (use 'read <slug>' to open):".to_string()];
    for post in BLOG_POSTS {
        lines.push(format!("  {}  [{}]  {}", post.date, post.slug, post.title));
    }
    lines.join("\n")
}

fn format_neofetch() -> String {
    "\
animesh@pulchowk-ioe
--------------------
Role:      Systems, Embedded & Networking Engineer
Campus:    Pulchowk Campus (IOE), Tribhuvan University
Location:  Lalitpur / Kathmandu, Nepal
Languages: Rust, C, C++, SystemVerilog, VHDL, Java
Runtime:   Leptos 0.8 -> wasm32-unknown-unknown
Shell:     animesh-sh (type 'help' for commands)"
        .to_string()
}

/// Evaluates a single shell command line without DOM side effects.
pub fn execute_command(raw: &str) -> ShellAction {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return ShellAction::Append(String::new());
    }

    let mut parts = trimmed.splitn(2, char::is_whitespace);
    let cmd = parts.next().unwrap_or("").to_lowercase();
    let arg = parts.next().unwrap_or("").trim();

    match cmd.as_str() {
        "clear" => ShellAction::Clear,
        "help" => ShellAction::Append(
            "AVAILABLE COMMANDS:
  whoami     - Short introduction and focus areas
  about      - Background in networking, systems, and hardware
  projects   - Selected GitHub repositories
  skills     - Languages, firmware, and networking stack
  blog       - List engineering notes & articles
  read       - Open a blog post (e.g. 'read custom-wire-protocols-netty')
  education  - Academic timeline
  contact    - Email and social links
  neofetch   - System & engineering summary
  ls / cat   - Browse virtual files (e.g. 'cat intro.txt')
  clear      - Clear terminal output"
                .to_string(),
        ),
        "whoami" | "intro" => ShellAction::Append(INTRO_TEXT.to_string()),
        "about" => ShellAction::Append(ABOUT_TEXT.to_string()),
        "projects" => ShellAction::Append(PROJECTS_TEXT.to_string()),
        "skills" => ShellAction::Append(SKILLS_TEXT.to_string()),
        "education" => ShellAction::Append(EDUCATION_TEXT.to_string()),
        "contact" => ShellAction::Append(CONTACT_TEXT.to_string()),
        "neofetch" | "specs" => ShellAction::Append(format_neofetch()),
        "blog" => ShellAction::Append(format_blog_list()),
        "pwd" => ShellAction::Append("/home/animesh".to_string()),
        "echo" => ShellAction::Append(arg.to_string()),
        "read" | "open" => {
            if arg.is_empty() {
                return ShellAction::Append(format!(
                    "usage: read <slug>\n\n{}",
                    format_blog_list()
                ));
            }
            if let Some(post) = find_post(arg) {
                ShellAction::OpenBlog(post.slug)
            } else {
                ShellAction::Append(format!(
                    "post not found: '{arg}'. Run 'blog' to list available slugs."
                ))
            }
        }
        "ls" => {
            let target = arg.trim_end_matches('/');
            if target.is_empty() || target == "~" || target == "." {
                ShellAction::Append(VIRTUAL_FILES.join("   "))
            } else if target == "blog" {
                let slugs: Vec<String> = BLOG_POSTS
                    .iter()
                    .map(|p| format!("{}.md", p.slug))
                    .collect();
                ShellAction::Append(slugs.join("   "))
            } else {
                ShellAction::Append(format!("ls: cannot access '{arg}': No such file or directory"))
            }
        }
        "cat" => {
            if arg.is_empty() {
                return ShellAction::Append("usage: cat <filename> (try 'ls' first)".to_string());
            }
            let normalized = arg.trim_start_matches("./").trim_start_matches("~/");
            match normalized {
                "intro.txt" => ShellAction::Append(INTRO_TEXT.to_string()),
                "about.txt" => ShellAction::Append(ABOUT_TEXT.to_string()),
                "projects.txt" => ShellAction::Append(PROJECTS_TEXT.to_string()),
                "skills.txt" => ShellAction::Append(SKILLS_TEXT.to_string()),
                "education.txt" => ShellAction::Append(EDUCATION_TEXT.to_string()),
                "contact.txt" => ShellAction::Append(CONTACT_TEXT.to_string()),
                _ => {
                    let slug = normalized.strip_prefix("blog/").unwrap_or(normalized);
                    if let Some(post) = find_post(slug) {
                        ShellAction::Append(format!(
                            "{} ({})\n{}\n\nSummary: {}\nRun 'read {}' to open the full formatted article below.",
                            post.title, post.date, "-".repeat(48), post.summary, post.slug
                        ))
                    } else {
                        ShellAction::Append(format!("cat: {arg}: No such file or directory"))
                    }
                }
            }
        }
        _ => ShellAction::Append(format!(
            "sh: {cmd}: command not found. Type 'help' for available commands."
        )),
    }
}

/// Completes command names or common arguments on Tab.
pub fn autocomplete_input(current: &str) -> Option<String> {
    let trimmed = current.trim_start();
    if trimmed.is_empty() {
        return None;
    }

    if let Some((cmd, rest)) = trimmed.split_once(char::is_whitespace) {
        let cmd_lower = cmd.to_lowercase();
        let arg = rest.trim_start();
        if cmd_lower == "read" || cmd_lower == "open" {
            let matches: Vec<&str> = BLOG_POSTS
                .iter()
                .map(|p| p.slug)
                .filter(|s| s.starts_with(arg))
                .collect();
            if matches.len() == 1 {
                return Some(format!("{cmd_lower} {}", matches[0]));
            }
        } else if cmd_lower == "cat" {
            let mut candidates: Vec<String> = VIRTUAL_FILES
                .iter()
                .filter(|f| !f.ends_with('/'))
                .map(|f| (*f).to_string())
                .collect();
            for post in BLOG_POSTS {
                candidates.push(format!("blog/{}.md", post.slug));
            }
            let matches: Vec<&String> = candidates.iter().filter(|c| c.starts_with(arg)).collect();
            if matches.len() == 1 {
                return Some(format!("cat {}", matches[0]));
            }
        }
        return None;
    }

    let lower = trimmed.to_lowercase();
    let matches: Vec<&str> = COMMANDS
        .iter()
        .copied()
        .filter(|c| c.starts_with(&lower))
        .collect();
    if matches.len() == 1 {
        Some(matches[0].to_string())
    } else {
        None
    }
}

#[component]
pub fn SimpleShell() -> impl IntoView {
    let active_post = expect_context::<RwSignal<Option<&'static str>>>();

    let input = RwSignal::new(String::new());
    let cmd_history = RwSignal::new(Vec::<String>::new());
    let history_cursor = RwSignal::new(Option::<usize>::None);
    let history = RwSignal::new(vec![HistoryEntry {
        cmd: "whoami".to_string(),
        output: INTRO_TEXT.to_string(),
    }]);

    let input_ref = NodeRef::<html::Input>::new();
    let output_ref = NodeRef::<html::Div>::new();

    Effect::new(move |_| {
        let _len = history.get().len();
        if let Some(el) = output_ref.get() {
            let scroll_h = el.scroll_height();
            el.set_scroll_top(scroll_h);
        }
    });

    let submit_cmd = move |raw: String| {
        let trimmed = raw.trim().to_string();
        if trimmed.is_empty() {
            return;
        }

        cmd_history.update(|cmds| {
            if cmds.last().map(|s| s.as_str()) != Some(&trimmed) {
                cmds.push(trimmed.clone());
            }
        });
        history_cursor.set(None);

        match execute_command(&trimmed) {
            ShellAction::Clear => {
                history.set(vec![]);
            }
            ShellAction::OpenBlog(slug) => {
                history.update(|h| {
                    h.push(HistoryEntry {
                        cmd: trimmed,
                        output: format!("Opening '{slug}' in #blog..."),
                    });
                });
                open_blog_post(active_post, slug, true);
            }
            ShellAction::Append(out) => {
                history.update(|h| {
                    h.push(HistoryEntry {
                        cmd: trimmed,
                        output: out,
                    });
                });
            }
        }
        input.set(String::new());
    };

    let quick_commands = ["whoami", "projects", "skills", "blog", "education", "contact", "help"];

    view! {
        <div id="shell" class="pt-4 space-y-3">
            <div class="rounded-xl bg-white dark:bg-[#0d1117] border border-zinc-200 dark:border-zinc-800/80 shadow-sm dark:shadow-none overflow-hidden font-mono text-xs transition-colors">
                // Terminal title bar
                <div class="px-4 py-2.5 bg-zinc-100/80 dark:bg-zinc-900/70 border-b border-zinc-200 dark:border-zinc-800/80 flex items-center justify-between">
                    <div class="flex items-center gap-2">
                        <div class="flex items-center gap-1.5">
                            <span class="w-2.5 h-2.5 rounded-full bg-zinc-300 dark:bg-zinc-700"></span>
                            <span class="w-2.5 h-2.5 rounded-full bg-zinc-300 dark:bg-zinc-700"></span>
                            <span class="w-2.5 h-2.5 rounded-full bg-zinc-300 dark:bg-zinc-700"></span>
                        </div>
                        <span class="text-zinc-600 dark:text-zinc-400 text-[11px] ml-1.5 flex items-center gap-1.5">
                            <TerminalIcon class="w-3.5 h-3.5 text-cyan-600 dark:text-cyan-400" />
                            <span>"animesh@pulchowk: ~"</span>
                        </span>
                    </div>

                    <button
                        type="button"
                        on:click=move |_| {
                            history.set(vec![HistoryEntry {
                                cmd: "whoami".to_string(),
                                output: INTRO_TEXT.to_string(),
                            }]);
                            input.set(String::new());
                        }
                        class="flex items-center gap-1 text-[11px] text-zinc-500 hover:text-zinc-900 dark:hover:text-zinc-200 transition-colors"
                        title="Reset shell"
                    >
                        <TrashIcon class="w-3 h-3" />
                        <span>"reset"</span>
                    </button>
                </div>

                // Scrollable output body
                <div
                    node_ref=output_ref
                    on:click=move |_| {
                        if let Some(el) = input_ref.get() {
                            let _ = el.focus();
                        }
                    }
                    class="p-4 space-y-3 max-h-64 overflow-y-auto cursor-text bg-white/60 dark:bg-transparent"
                >
                    {move || {
                        history
                            .get()
                            .into_iter()
                            .map(|item| {
                                view! {
                                    <div class="space-y-1">
                                        <div class="flex items-center gap-2 text-zinc-900 dark:text-zinc-100">
                                            <span class="text-cyan-600 dark:text-cyan-400 font-semibold">"$"</span>
                                            <span class="font-medium">{item.cmd}</span>
                                        </div>
                                        {(!item.output.is_empty()).then(|| view! {
                                            <pre class="pl-4 text-zinc-600 dark:text-zinc-300 whitespace-pre-wrap leading-relaxed font-mono text-[12px]">
                                                {item.output}
                                            </pre>
                                        })}
                                    </div>
                                }
                            })
                            .collect_view()
                    }}
                </div>

                // Prompt input bar
                <div class="px-4 py-2.5 bg-zinc-50/90 dark:bg-zinc-900/40 border-t border-zinc-200 dark:border-zinc-800/80 flex items-center gap-2">
                    <span class="text-cyan-600 dark:text-cyan-400 font-bold">"$"</span>
                    <input
                        node_ref=input_ref
                        type="text"
                        aria-label="Interactive shell command input"
                        prop:value=move || input.get()
                        on:input=move |ev| {
                            history_cursor.set(None);
                            input.set(event_target_value(&ev));
                        }
                        on:keydown=move |ev| {
                            match ev.key().as_str() {
                                "Enter" => {
                                    ev.prevent_default();
                                    submit_cmd(input.get_untracked());
                                }
                                "ArrowUp" => {
                                    ev.prevent_default();
                                    let cmds = cmd_history.get_untracked();
                                    if cmds.is_empty() {
                                        return;
                                    }
                                    let next_idx = match history_cursor.get_untracked() {
                                        None => cmds.len() - 1,
                                        Some(0) => 0,
                                        Some(i) => i - 1,
                                    };
                                    history_cursor.set(Some(next_idx));
                                    input.set(cmds[next_idx].clone());
                                }
                                "ArrowDown" => {
                                    ev.prevent_default();
                                    let cmds = cmd_history.get_untracked();
                                    match history_cursor.get_untracked() {
                                        None => {}
                                        Some(i) if i + 1 < cmds.len() => {
                                            let next_idx = i + 1;
                                            history_cursor.set(Some(next_idx));
                                            input.set(cmds[next_idx].clone());
                                        }
                                        Some(_) => {
                                            history_cursor.set(None);
                                            input.set(String::new());
                                        }
                                    }
                                }
                                "Tab" => {
                                    ev.prevent_default();
                                    if let Some(completed) = autocomplete_input(&input.get_untracked()) {
                                        input.set(completed);
                                    }
                                }
                                _ => {}
                            }
                        }
                        placeholder="Type 'help', 'blog', 'projects', or Tab to complete..."
                        class="flex-1 bg-transparent text-zinc-900 dark:text-zinc-100 placeholder-zinc-400 dark:placeholder-zinc-600 focus:outline-none font-mono text-xs"
                    />
                    <button
                        type="button"
                        on:click=move |_| submit_cmd(input.get_untracked())
                        aria-label="Run command"
                        class="p-1.5 rounded-md bg-cyan-500/10 hover:bg-cyan-500/20 text-cyan-700 dark:text-cyan-400 border border-cyan-500/30 transition-colors"
                    >
                        <CornerDownLeftIcon class="w-3.5 h-3.5" />
                    </button>
                </div>
            </div>

            // Quick command chips
            <div class="flex flex-wrap items-center gap-1.5 font-mono text-[11px]">
                <span class="text-zinc-500 mr-1">"try:"</span>
                {quick_commands
                    .into_iter()
                    .map(|cmd| {
                        view! {
                            <button
                                type="button"
                                on:click=move |_| submit_cmd(cmd.to_string())
                                class="px-2.5 py-1 rounded-md bg-white dark:bg-zinc-900/60 border border-zinc-200 dark:border-zinc-800 text-zinc-600 dark:text-zinc-300 hover:text-cyan-700 dark:hover:text-cyan-300 hover:border-cyan-500/40 transition-colors"
                            >
                                {cmd}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn executes_intro_and_virtual_fs_commands() {
        match execute_command("whoami") {
            ShellAction::Append(out) => assert!(out.contains("Animesh Dhakal")),
            other => panic!("unexpected action: {other:?}"),
        }

        match execute_command("cat skills.txt") {
            ShellAction::Append(out) => assert!(out.contains("Rust")),
            other => panic!("unexpected action: {other:?}"),
        }
    }

    #[test]
    fn opens_blog_posts_and_handles_missing_slug() {
        assert_eq!(
            execute_command("read custom-wire-protocols-netty"),
            ShellAction::OpenBlog("custom-wire-protocols-netty")
        );
        match execute_command("read unknown-post") {
            ShellAction::Append(out) => assert!(out.contains("post not found")),
            other => panic!("unexpected action: {other:?}"),
        }
    }

    #[test]
    fn autocompletes_commands_and_blog_slugs() {
        assert_eq!(autocomplete_input("who"), Some("whoami".to_string()));
        assert_eq!(
            autocomplete_input("read custom-"),
            Some("read custom-wire-protocols-netty".to_string())
        );
        assert_eq!(autocomplete_input("cat edu"), Some("cat education.txt".to_string()));
    }
}
