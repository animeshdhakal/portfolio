#[derive(Clone, Copy, PartialEq, Eq)]
pub struct BlogPost {
    pub slug: &'static str,
    pub title: &'static str,
    pub date: &'static str,
    pub read_time: &'static str,
    pub tags: &'static [&'static str],
    pub summary: &'static str,
    pub content: &'static str,
}

pub const BLOG_POSTS: &[BlogPost] = &[
    BlogPost {
        slug: "custom-wire-protocols-netty",
        title: "Designing Custom Binary Wire Protocols with Netty",
        date: "2026-11-18",
        read_time: "4 min read",
        tags: &["Networking", "Netty", "Protocols"],
        summary: "Notes on length-prefixed framing, partial TCP reads, and zero-copy ByteBuf pipelines when building an IoT messaging broker.",
        content: include_str!("../posts/custom-wire-protocols-netty.md"),
    },
    BlogPost {
        slug: "building-rv32i-emulator-rust",
        title: "Decoding RV32I Instructions in Rust",
        date: "2026-10-04",
        read_time: "5 min read",
        tags: &["RISC-V", "Rust", "Systems"],
        summary: "How fixed-width 32-bit instruction encoding, sign-extended immediates, and a clean memory bus trait simplify writing a RISC-V emulator.",
        content: include_str!("../posts/building-rv32i-emulator-rust.md"),
    },
    BlogPost {
        slug: "x86-paging-and-interrupts",
        title: "From Real Mode to Paging and Interrupts on x86",
        date: "2026-08-22",
        read_time: "4 min read",
        tags: &["OS Dev", "x86", "Systems"],
        summary: "Walking through GDT setup, IDT descriptors, and two-level page tables in a hobby kernel.",
        content: include_str!("../posts/x86-paging-and-interrupts.md"),
    },
];

pub fn find_post(slug: &str) -> Option<&'static BlogPost> {
    let needle = slug.trim().trim_end_matches(".md");
    BLOG_POSTS.iter().find(|p| p.slug == needle)
}

pub fn all_tags() -> Vec<&'static str> {
    let mut tags = Vec::new();
    for post in BLOG_POSTS {
        for &tag in post.tags {
            if !tags.contains(&tag) {
                tags.push(tag);
            }
        }
    }
    tags
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_posts_with_or_without_md_suffix() {
        assert!(find_post("custom-wire-protocols-netty").is_some());
        assert!(find_post("building-rv32i-emulator-rust.md").is_some());
        assert!(find_post("does-not-exist").is_none());
    }

    #[test]
    fn collects_unique_tags() {
        let tags = all_tags();
        assert!(tags.contains(&"Networking"));
        assert!(tags.contains(&"Systems"));
        assert_eq!(tags.iter().filter(|&&t| t == "Systems").count(), 1);
    }
}
