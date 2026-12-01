use crate::{P, Post, Section, TocSection};
use leptos::prelude::*;

pub const FILE_WRITING_POST: Post = Post {
    slug: "file-writing",
    title: "File Writing",
    date: "2026-11-24",
    summary: "This post will cover the file writing capabilities of the harness.",
    sections: &[
        TocSection {
            id: "file-writing",
            title: "File Writing",
        },
    ],
    body: FileWriting,
};

#[component]
fn FileWriting() -> AnyView {
    view! {
        <div class="space-y-6 leading-relaxed text-zinc-300">
            <P>"File writing is a core capability of any harness. It allows the harness to read and write files to the local filesystem. This is a powerful capability that allows the harness to interact with the local environment and resources."</P>
        </div>
    }
    .into_any()
}