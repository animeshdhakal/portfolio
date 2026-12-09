use leptos::prelude::*;
use crate::blog::{all_tags, find_post, BLOG_POSTS};
use crate::icons::ArrowUpRightIcon;
use crate::markdown::render_markdown;

pub fn open_blog_post(active_post: RwSignal<Option<&'static str>>, slug: &'static str, scroll_to_blog: bool) {
    active_post.set(Some(slug));
    if let Some(window) = web_sys::window() {
        let _ = window.location().set_hash(&format!("blog/{slug}"));
        if scroll_to_blog {
            if let Some(doc) = window.document() {
                if let Some(el) = doc.get_element_by_id("blog") {
                    el.scroll_into_view();
                }
            }
        }
    }
}

pub fn close_blog_post(active_post: RwSignal<Option<&'static str>>) {
    active_post.set(None);
    if let Some(window) = web_sys::window() {
        let _ = window.location().set_hash("blog");
    }
}

#[component]
pub fn Blog() -> impl IntoView {
    let active_post = expect_context::<RwSignal<Option<&'static str>>>();
    let selected_tag = RwSignal::new(Option::<&'static str>::None);
    let tags = all_tags();

    view! {
        <section id="blog" class="py-14 border-t border-zinc-200 dark:border-zinc-800/60 transition-colors">
            <div class="max-w-4xl mx-auto px-6 space-y-6">
                {move || {
                    if let Some(slug) = active_post.get() {
                        if let Some(post) = find_post(slug) {
                            let post_idx = BLOG_POSTS.iter().position(|p| p.slug == post.slug).unwrap_or(0);
                            let prev_post = if post_idx > 0 { Some(BLOG_POSTS[post_idx - 1]) } else { None };
                            let next_post = BLOG_POSTS.get(post_idx + 1).copied();

                            return view! {
                                <div class="space-y-6">
                                    <div class="flex items-center justify-between gap-4">
                                        <button
                                            on:click=move |_| close_blog_post(active_post)
                                            class="inline-flex items-center gap-1.5 text-xs font-mono text-zinc-500 hover:text-cyan-600 dark:text-zinc-400 dark:hover:text-cyan-400 transition-colors"
                                        >
                                            <span>"←"</span>
                                            <span>"all posts"</span>
                                        </button>
                                        <span class="text-xs font-mono text-zinc-500">
                                            {format!("{} • {}", post.date, post.read_time)}
                                        </span>
                                    </div>

                                    <header class="space-y-3 pb-4 border-b border-zinc-200 dark:border-zinc-800/60">
                                        <h2 class="text-2xl sm:text-3xl font-bold tracking-tight text-zinc-900 dark:text-white">
                                            {post.title}
                                        </h2>
                                        <div class="flex flex-wrap items-center gap-2">
                                            {post.tags.iter().map(|&tag| {
                                                view! {
                                                    <span class="px-2 py-0.5 rounded-md text-[11px] font-mono bg-zinc-100 dark:bg-zinc-900 text-cyan-700 dark:text-cyan-400 border border-zinc-200 dark:border-zinc-800">
                                                        {tag}
                                                    </span>
                                                }
                                            }).collect_view()}
                                        </div>
                                    </header>

                                    <article class="space-y-4">
                                        {render_markdown(post.content, true)}
                                    </article>

                                    <footer class="pt-6 mt-8 border-t border-zinc-200 dark:border-zinc-800/60 flex flex-wrap items-center justify-between gap-3 text-xs font-mono">
                                        <div>
                                            {prev_post.map(|prev| view! {
                                                <button
                                                    on:click=move |_| open_blog_post(active_post, prev.slug, true)
                                                    class="text-zinc-600 dark:text-zinc-400 hover:text-cyan-600 dark:hover:text-cyan-400 transition-colors text-left"
                                                >
                                                    {format!("← {}", prev.title)}
                                                </button>
                                            })}
                                        </div>
                                        <div>
                                            {next_post.map(|next| view! {
                                                <button
                                                    on:click=move |_| open_blog_post(active_post, next.slug, true)
                                                    class="text-zinc-600 dark:text-zinc-400 hover:text-cyan-600 dark:hover:text-cyan-400 transition-colors text-right"
                                                >
                                                    {format!("{} →", next.title)}
                                                </button>
                                            })}
                                        </div>
                                    </footer>
                                </div>
                            }.into_any();
                        }
                    }

                    let filtered_posts: Vec<_> = BLOG_POSTS
                        .iter()
                        .copied()
                        .filter(|p| {
                            selected_tag
                                .get()
                                .map(|tag| p.tags.contains(&tag))
                                .unwrap_or(true)
                        })
                        .collect();

                    view! {
                        <div class="space-y-6">
                            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                                <h2 class="text-lg font-mono font-semibold text-zinc-900 dark:text-zinc-100 flex items-center gap-2 transition-colors">
                                    <span class="text-cyan-600 dark:text-cyan-400 font-bold">"03."</span>
                                    "Blog & Notes"
                                </h2>

                                <div class="flex flex-wrap items-center gap-1.5 text-[11px] font-mono">
                                    <button
                                        on:click=move |_| selected_tag.set(None)
                                        class=move || {
                                            if selected_tag.get().is_none() {
                                                "px-2.5 py-1 rounded-md bg-cyan-500/15 text-cyan-700 dark:text-cyan-300 border border-cyan-500/30 transition-colors"
                                            } else {
                                                "px-2.5 py-1 rounded-md text-zinc-500 hover:text-zinc-900 dark:text-zinc-400 dark:hover:text-zinc-100 border border-transparent hover:border-zinc-300 dark:hover:border-zinc-800 transition-colors"
                                            }
                                        }
                                    >
                                        "all"
                                    </button>
                                    {tags.clone().into_iter().map(|tag| {
                                        view! {
                                            <button
                                                on:click=move |_| selected_tag.set(Some(tag))
                                                class=move || {
                                                    if selected_tag.get() == Some(tag) {
                                                        "px-2.5 py-1 rounded-md bg-cyan-500/15 text-cyan-700 dark:text-cyan-300 border border-cyan-500/30 transition-colors"
                                                    } else {
                                                        "px-2.5 py-1 rounded-md text-zinc-500 hover:text-zinc-900 dark:text-zinc-400 dark:hover:text-zinc-100 border border-transparent hover:border-zinc-300 dark:hover:border-zinc-800 transition-colors"
                                                    }
                                                }
                                            >
                                                {tag}
                                            </button>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>

                            <div class="divide-y divide-zinc-200 dark:divide-zinc-800/60 transition-colors">
                                {filtered_posts.into_iter().map(|post| {
                                    let tags_label = post.tags.join(" • ");
                                    view! {
                                        <button
                                            type="button"
                                            on:click=move |_| open_blog_post(active_post, post.slug, false)
                                            class="group w-full text-left py-5 transition-all hover:pl-2"
                                        >
                                            <div class="flex flex-col sm:flex-row sm:items-baseline justify-between gap-1">
                                                <h3 class="text-base font-semibold font-mono text-zinc-900 dark:text-zinc-100 group-hover:text-cyan-600 dark:group-hover:text-cyan-300 transition-colors flex items-center gap-1.5">
                                                    <span>{post.title}</span>
                                                    <ArrowUpRightIcon class="w-3.5 h-3.5 text-zinc-400 dark:text-zinc-600 group-hover:text-cyan-600 dark:group-hover:text-cyan-400 transition-colors shrink-0" />
                                                </h3>
                                                <div class="flex items-center gap-2 text-xs font-mono shrink-0">
                                                    <span class="text-cyan-700 dark:text-cyan-400 font-medium">{post.date}</span>
                                                    <span class="text-zinc-400 dark:text-zinc-600">"•"</span>
                                                    <span class="text-zinc-500 text-[11px]">{post.read_time}</span>
                                                </div>
                                            </div>
                                            <p class="text-xs sm:text-sm text-zinc-600 dark:text-zinc-400 mt-2 leading-relaxed max-w-2xl font-sans transition-colors">
                                                {post.summary}
                                            </p>
                                            <div class="mt-2.5 text-[11px] font-mono text-zinc-500">
                                                {tags_label}
                                            </div>
                                        </button>
                                    }
                                }).collect_view()}
                            </div>
                        </div>
                    }.into_any()
                }}
            </div>
        </section>
    }
}
