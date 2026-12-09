use leptos::prelude::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InlineSpan {
    Text(String),
    Bold(String),
    Italic(String),
    Code(String),
    Link { label: String, url: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Heading { level: u8, spans: Vec<InlineSpan> },
    Paragraph(Vec<InlineSpan>),
    CodeBlock { lang: String, code: String },
    Blockquote(Vec<InlineSpan>),
    BulletList(Vec<Vec<InlineSpan>>),
    OrderedList(Vec<Vec<InlineSpan>>),
    HorizontalRule,
}

fn is_safe_url(url: &str) -> bool {
    let u = url.trim();
    u.starts_with("https://")
        || u.starts_with("http://")
        || u.starts_with('/')
        || u.starts_with('#')
        || u.starts_with("mailto:")
}

/// Parses inline markdown spans (`code`, **bold**, [label](url)).
pub fn parse_inline(input: &str) -> Vec<InlineSpan> {
    let mut spans = Vec::new();
    let mut buf = String::new();
    let bytes = input.as_bytes();
    let mut i = 0;

    let flush_buf = |buf: &mut String, spans: &mut Vec<InlineSpan>| {
        if !buf.is_empty() {
            spans.push(InlineSpan::Text(std::mem::take(buf)));
        }
    };

    while i < bytes.len() {
        // Inline code: `...`
        if bytes[i] == b'`' {
            if let Some(end) = input[i + 1..].find('`') {
                flush_buf(&mut buf, &mut spans);
                spans.push(InlineSpan::Code(input[i + 1..i + 1 + end].to_string()));
                i += end + 2;
                continue;
            }
        }

        // Bold: **...**
        if input[i..].starts_with("**") {
            if let Some(end) = input[i + 2..].find("**") {
                flush_buf(&mut buf, &mut spans);
                spans.push(InlineSpan::Bold(input[i + 2..i + 2 + end].to_string()));
                i += end + 4;
                continue;
            }
        }

        // Italic: *...*
        if bytes[i] == b'*' {
            if let Some(end) = input[i + 1..].find('*') {
                if end > 0 {
                    flush_buf(&mut buf, &mut spans);
                    spans.push(InlineSpan::Italic(input[i + 1..i + 1 + end].to_string()));
                    i += end + 2;
                    continue;
                }
            }
        }

        // Link: [label](url)
        if bytes[i] == b'[' {
            if let Some(close_bracket) = input[i + 1..].find(']') {
                let after_bracket = i + 1 + close_bracket + 1;
                if input[after_bracket..].starts_with('(') {
                    if let Some(close_paren) = input[after_bracket + 1..].find(')') {
                        let label = &input[i + 1..i + 1 + close_bracket];
                        let url = &input[after_bracket + 1..after_bracket + 1 + close_paren];
                        if is_safe_url(url) {
                            flush_buf(&mut buf, &mut spans);
                            spans.push(InlineSpan::Link {
                                label: label.to_string(),
                                url: url.trim().to_string(),
                            });
                            i = after_bracket + 1 + close_paren + 1;
                            continue;
                        }
                    }
                }
            }
        }

        let ch = input[i..].chars().next().unwrap();
        buf.push(ch);
        i += ch.len_utf8();
    }

    flush_buf(&mut buf, &mut spans);
    spans
}

fn parse_ordered_prefix(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    let dot_idx = trimmed.find(". ")?;
    if dot_idx > 0 && trimmed[..dot_idx].bytes().all(|b| b.is_ascii_digit()) {
        Some(&trimmed[dot_idx + 2..])
    } else {
        None
    }
}

fn parse_bullet_prefix(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    trimmed
        .strip_prefix("- ")
        .or_else(|| trimmed.strip_prefix("* "))
}

/// Parses a subset of Markdown into structured blocks.
pub fn parse_markdown(src: &str, skip_first_h1: bool) -> Vec<Block> {
    let mut blocks = Vec::new();
    let lines: Vec<&str> = src.lines().collect();
    let mut i = 0;
    let mut skipped_h1 = false;

    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();

        if trimmed.is_empty() {
            i += 1;
            continue;
        }

        // Horizontal rule: --- or ***
        if trimmed == "---" || trimmed == "***" {
            blocks.push(Block::HorizontalRule);
            i += 1;
            continue;
        }

        // Fenced code block
        if let Some(lang) = trimmed.strip_prefix("```") {
            let lang = lang.trim().to_string();
            i += 1;
            let mut code_lines = Vec::new();
            while i < lines.len() && !lines[i].trim().starts_with("```") {
                code_lines.push(lines[i]);
                i += 1;
            }
            if i < lines.len() {
                i += 1; // consume closing ```
            }
            blocks.push(Block::CodeBlock {
                lang,
                code: code_lines.join("\n"),
            });
            continue;
        }

        // Headings
        if let Some(rest) = trimmed.strip_prefix("### ") {
            blocks.push(Block::Heading {
                level: 3,
                spans: parse_inline(rest),
            });
            i += 1;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("## ") {
            blocks.push(Block::Heading {
                level: 2,
                spans: parse_inline(rest),
            });
            i += 1;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("# ") {
            if skip_first_h1 && !skipped_h1 {
                skipped_h1 = true;
            } else {
                blocks.push(Block::Heading {
                    level: 1,
                    spans: parse_inline(rest),
                });
            }
            i += 1;
            continue;
        }

        // Blockquote
        if let Some(rest) = trimmed.strip_prefix("> ") {
            let mut quote_lines = vec![rest];
            i += 1;
            while i < lines.len() {
                if let Some(next_q) = lines[i].trim().strip_prefix("> ") {
                    quote_lines.push(next_q);
                    i += 1;
                } else {
                    break;
                }
            }
            blocks.push(Block::Blockquote(parse_inline(&quote_lines.join(" "))));
            continue;
        }

        // Unordered list
        if parse_bullet_prefix(trimmed).is_some() {
            let mut items = Vec::new();
            while i < lines.len() {
                if let Some(item) = parse_bullet_prefix(lines[i].trim()) {
                    items.push(parse_inline(item));
                    i += 1;
                } else {
                    break;
                }
            }
            blocks.push(Block::BulletList(items));
            continue;
        }

        // Ordered list
        if parse_ordered_prefix(trimmed).is_some() {
            let mut items = Vec::new();
            while i < lines.len() {
                if let Some(item) = parse_ordered_prefix(lines[i].trim()) {
                    items.push(parse_inline(item));
                    i += 1;
                } else {
                    break;
                }
            }
            blocks.push(Block::OrderedList(items));
            continue;
        }

        // Paragraph
        let mut para_lines = Vec::new();
        while i < lines.len() {
            let t = lines[i].trim();
            if t.is_empty()
                || t == "---"
                || t == "***"
                || t.starts_with("```")
                || t.starts_with("# ")
                || t.starts_with("## ")
                || t.starts_with("### ")
                || t.starts_with("> ")
                || parse_bullet_prefix(t).is_some()
                || parse_ordered_prefix(t).is_some()
            {
                break;
            }
            para_lines.push(t);
            i += 1;
        }
        if !para_lines.is_empty() {
            blocks.push(Block::Paragraph(parse_inline(&para_lines.join(" "))));
        }
    }

    blocks
}

fn render_inline(spans: Vec<InlineSpan>) -> impl IntoView {
    spans
        .into_iter()
        .map(|span| match span {
            InlineSpan::Text(t) => view! { <span>{t}</span> }.into_any(),
            InlineSpan::Bold(t) => view! {
                <strong class="font-semibold text-zinc-900 dark:text-zinc-100">{t}</strong>
            }
            .into_any(),
            InlineSpan::Italic(t) => view! {
                <em class="italic text-zinc-700 dark:text-zinc-200">{t}</em>
            }
            .into_any(),
            InlineSpan::Code(t) => view! {
                <code class="px-1.5 py-0.5 rounded bg-zinc-100 dark:bg-zinc-800/80 text-cyan-700 dark:text-cyan-300 font-mono text-[12px] border border-zinc-200/80 dark:border-zinc-700/60">
                    {t}
                </code>
            }
            .into_any(),
            InlineSpan::Link { label, url } => view! {
                <a
                    href=url
                    target="_blank"
                    rel="noopener noreferrer"
                    class="text-cyan-700 dark:text-cyan-400 underline underline-offset-4 decoration-cyan-500/40 hover:decoration-cyan-500 transition-colors"
                >
                    {label}
                </a>
            }
            .into_any(),
        })
        .collect_view()
}

pub fn render_markdown(src: &str, skip_first_h1: bool) -> impl IntoView {
    let blocks = parse_markdown(src, skip_first_h1);

    blocks
        .into_iter()
        .map(|block| match block {
            Block::Heading { level: 1, spans } => view! {
                <h2 class="text-xl sm:text-2xl font-bold text-zinc-900 dark:text-white pt-5 pb-1 tracking-tight">
                    {render_inline(spans)}
                </h2>
            }
            .into_any(),
            Block::Heading { level: 2, spans } => view! {
                <h3 class="text-lg sm:text-xl font-semibold text-zinc-900 dark:text-zinc-100 pt-5 pb-1 tracking-tight">
                    {render_inline(spans)}
                </h3>
            }
            .into_any(),
            Block::Heading { level: _, spans } => view! {
                <h4 class="text-base font-semibold text-zinc-800 dark:text-zinc-200 pt-3">
                    {render_inline(spans)}
                </h4>
            }
            .into_any(),
            Block::Paragraph(spans) => view! {
                <p class="text-sm sm:text-[15px] text-zinc-600 dark:text-zinc-300 leading-relaxed">
                    {render_inline(spans)}
                </p>
            }
            .into_any(),
            Block::CodeBlock { lang, code } => view! {
                <div class="rounded-xl overflow-hidden border border-zinc-200 dark:border-zinc-800 bg-zinc-900 dark:bg-[#0d1117] my-2">
                    {(!lang.is_empty()).then(|| view! {
                        <div class="px-3.5 py-1.5 border-b border-zinc-800 bg-zinc-950/60 text-[11px] font-mono text-zinc-400 uppercase tracking-wider">
                            {lang}
                        </div>
                    })}
                    <pre class="p-4 overflow-x-auto font-mono text-xs text-zinc-200 leading-relaxed">
                        <code>{code}</code>
                    </pre>
                </div>
            }
            .into_any(),
            Block::Blockquote(spans) => view! {
                <blockquote class="pl-4 border-l-2 border-cyan-500/70 text-sm text-zinc-600 dark:text-zinc-300 italic py-0.5">
                    {render_inline(spans)}
                </blockquote>
            }
            .into_any(),
            Block::BulletList(items) => view! {
                <ul class="space-y-1.5 pl-4 text-sm sm:text-[15px] text-zinc-600 dark:text-zinc-300 list-disc marker:text-cyan-600 dark:marker:text-cyan-400">
                    {items
                        .into_iter()
                        .map(|item| view! { <li class="leading-relaxed pl-1">{render_inline(item)}</li> })
                        .collect_view()}
                </ul>
            }
            .into_any(),
            Block::OrderedList(items) => view! {
                <ol class="space-y-1.5 pl-5 text-sm sm:text-[15px] text-zinc-600 dark:text-zinc-300 list-decimal marker:text-cyan-600 dark:marker:text-cyan-400 marker:font-mono marker:text-xs">
                    {items
                        .into_iter()
                        .map(|item| view! { <li class="leading-relaxed pl-1">{render_inline(item)}</li> })
                        .collect_view()}
                </ol>
            }
            .into_any(),
            Block::HorizontalRule => view! {
                <hr class="my-4 border-zinc-200 dark:border-zinc-800/80" />
            }
            .into_any(),
        })
        .collect_view()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_inline_spans_accurately() {
        let spans = parse_inline("Hello **world** and *italics* with `code` and [link](https://example.com).");
        assert_eq!(
            spans,
            vec![
                InlineSpan::Text("Hello ".into()),
                InlineSpan::Bold("world".into()),
                InlineSpan::Text(" and ".into()),
                InlineSpan::Italic("italics".into()),
                InlineSpan::Text(" with ".into()),
                InlineSpan::Code("code".into()),
                InlineSpan::Text(" and ".into()),
                InlineSpan::Link {
                    label: "link".into(),
                    url: "https://example.com".into()
                },
                InlineSpan::Text(".".into()),
            ]
        );
    }

    #[test]
    fn rejects_unsafe_link_schemes() {
        let spans = parse_inline("Bad [xss](javascript:alert(1)) link.");
        assert_eq!(
            spans,
            vec![InlineSpan::Text("Bad [xss](javascript:alert(1)) link.".into())]
        );
    }

    #[test]
    fn parses_blocks_and_skips_first_h1_when_requested() {
        let md = "# Title\n\nIntro **text**.\n\n## Section\n\n- one\n- two\n\n```rust\nlet x = 1;\n```\n";
        let blocks = parse_markdown(md, true);
        assert_eq!(blocks.len(), 4);
        assert!(matches!(blocks[0], Block::Paragraph(_)));
        assert!(matches!(blocks[1], Block::Heading { level: 2, .. }));
        assert!(matches!(blocks[2], Block::BulletList(_)));
        assert_eq!(
            blocks[3],
            Block::CodeBlock {
                lang: "rust".into(),
                code: "let x = 1;".into()
            }
        );
    }

    #[test]
    fn parses_ordered_lists_and_blockquotes() {
        let md = "> Important note.\n\n---\n\n1. First\n2. Second\n";
        let blocks = parse_markdown(md, false);
        assert_eq!(blocks.len(), 3);
        assert!(matches!(blocks[0], Block::Blockquote(_)));
        assert_eq!(blocks[1], Block::HorizontalRule);
        assert!(matches!(blocks[2], Block::OrderedList(ref items) if items.len() == 2));
    }
}
