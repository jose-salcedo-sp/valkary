use crate::{CodeExcerpt, Link, Mermaid, P, Post, Section, TocSection, site_url};
use leptos::prelude::*;

const WRITE_FILE_DIAGRAM: &str = r#"sequenceDiagram
    participant User
    participant Session
    participant Model
    participant Tools as FsTools
    participant Disk

    User->>Session: Ask to change notes.txt
    Session->>Model: Round 1
    Model-->>Session: Thinking trace, then read_file
    Session->>Tools: read_file(notes.txt)
    Tools->>Disk: Read current file
    Disk-->>Tools: Current contents
    Tools-->>Session: Tool result
    Session->>Model: Round 2 with read result
    Model-->>Session: Thinking trace, then write_file
    Session->>Tools: write_file(path, complete contents)
    Tools->>Disk: Validate and replace file
    Disk-->>Tools: Write complete
    Tools-->>Session: overwrote, bytes, lines
    Session->>Model: Round 3 with write result
    Model-->>Session: Thinking trace, then answer"#;

const TOOL_SPEC_EXCERPT: &str = r#"ToolRequest::WriteFile {
    path: PathBuf,
    contents: String,
}

"contents replaces the whole file: always send the complete new file,
never a diff, excerpt, or placeholder ... To change an existing file,
read it first.""#;

const STEP_CLASS: &str = "font-semibold text-zinc-100";

pub const WRITING_FILES_POST: Post = Post {
    slug: "writing-files",
    title: "Writing Files",
    date: "2026-11-30",
    summary: "Adding a whole-file write tool without letting the model write outside its workspace.",
    sections: &[
        TocSection {
            id: "our-first-write",
            title: "Our First Write",
        },
        TocSection {
            id: "why-whole-files",
            title: "Why Whole Files?",
        },
        TocSection {
            id: "safe-write",
            title: "The Write Boundary",
        },
        TocSection {
            id: "agent-loop",
            title: "Back Through the Agent Loop",
        },
        TocSection {
            id: "where-we-stand",
            title: "Where We Stand",
        },
    ],
    body: WritingFiles,
};

#[component]
fn WritingFiles() -> AnyView {
    view! {
        <div class="space-y-6 leading-relaxed text-zinc-300">
            <P>
                "Reading a file gave the harness useful context, but it could not act on what it learned. The next tool closes that gap. "
                <code>"write_file"</code>
                " creates a UTF-8 text file or replaces one that already exists. That sounds like one call to "
                <code>"std::fs::write"</code>
                ", but giving a model write access changes the harness pipeline: the tool must constrain the mutation, report what changed, and feed that result into the next model round."
            </P>

            <Section title="Our First Write" id="our-first-write">
                <P>
                    "The visible result is deliberately small. The transcript gets a "
                    <code>"write_file"</code>
                    " chip with the requested path and, when it finishes, whether the file was created or updated plus its byte count. The model receives the same result as text, for example "
                    <code>"overwrote `notes.txt`: 31 bytes, 2 lines"</code>
                    ". The UI does not scrape that sentence. "
                    <code>"ToolOutput"</code>
                    " also carries a structured "
                    <code>"FileWrite"</code>
                    " with the path, "
                    <code>"WriteKind"</code>
                    ", bytes, and lines."
                </P>

                <img
                    src=site_url("/post-imgs/harness/secret_number_write.png")
                    alt="Secret number write"
                    width="1920"
                    height="1080"
                    loading="lazy"
                    decoding="async"
                    class="w-full rounded-xl border border-zinc-800 object-cover transition duration-300 hover:scale-[1.01] motion-reduce:transition-none motion-reduce:hover:scale-100"
                />

                <P>"And if we check the file we can see that it did indeed write the number 7 to a new file called " <code>"secret_number.txt"</code> ". And that this model is not too bright to be honest hahaha. The secret number appears in the thinking traces and even when telling it not to disclose it to me because I wanted to guess it; it just put it behind parenthesis and called it a day."</P>

                <P>
                    "The request boundary is also small. "
                    <code>"ToolRequest::parse"</code>
                    " accepts only a known tool name and JSON with both "
                    <code>"path"</code>
                    " and "
                    <code>"contents"</code>
                    ". A blank path is rejected before the filesystem adapter runs."
                </P>
                <CodeExcerpt code=TOOL_SPEC_EXCERPT/>
            </Section>

            <Section title="Why Whole Files?" id="why-whole-files">
                <P>
                    "There is no patch format in this version. The model sends the complete new file and the tool replaces the old one. That removes a failure mode from the harness: there is no diff hunk to match, no line offset to get wrong, and no partly applied patch. This matters when the model making the edit is a small local model such as Bonsai 2 9B. The harness asks it for the desired end state instead of asking it to produce a second little program that transforms one state into another."
                </P>

                <P>
                    "Whole-file replacement is simpler, not free. The complete file has to travel through the model's context and back in the tool arguments, so larger files cost more tokens. The implementation also rejects contents over 256 KiB by default. A patch tool could make large edits cheaper, but it would need its own parsing, matching, conflict reporting, and retry behavior. That is complexity we can add after we can measure that we need it."
                </P>

                <P>
                    "Replacement creates another risk: a model can omit code it did not know was there. Both the tool description and the default system prompt say to read an existing file before rewriting it, send the complete contents, and never send a diff, excerpt, or placeholder. But that is a risk that we will have to live with for now because I don't want to implement a diffing mechanism for now and we only really care about the concept, not so much the intricacies of how to implement it on this post."
                </P>
            </Section>

            <Section title="The Write Boundary" id="safe-write">
                <P>
                    <span class=STEP_CLASS>"1. Validate the mutation. "</span>
                    "Before touching a file, the tool checks that the target belongs to the workspace and that the complete contents fit within the write limit. Invalid requests become tool errors instead of filesystem changes. Valid requests may create missing parent directories, so creating a new nested file is still one tool call."
                </P>

                <P>
                    <span class=STEP_CLASS>"2. Replace the file as one operation. "</span>
                    "The adapter prepares the complete replacement before swapping it into place. The meaningful guarantee for the harness is that a failed write does not leave a partially written target for the next read."
                </P>

                <P>
                    <span class=STEP_CLASS>"3. Return the new state to the loop. "</span>
                    "Success records whether the file was created or overwritten, along with its path and size. Failure returns a typed error. Either result becomes a tool message in the transcript, so the next inference reasons from the outcome of the mutation rather than assuming it worked."
                </P>
            </Section>

            <Section title="Back Through the Agent Loop" id="agent-loop">
                <P>
                    "A useful edit takes three model responses in the loop-level test. First, the model thinks about the request and calls "
                    <code>"read_file"</code>
                    ". The session parses the call, runs it through the "
                    <code>"ToolExecutor"</code>
                    ", records the file contents as a tool message, and starts the next inference. The current turn's thinking trace is also kept in that next request, so a thinking model does not have to reconstruct its plan after every tool result."
                </P>

                <P>
                    "On round two the model can reason over the current file and call "
                    <code>"write_file"</code>
                    " with the complete replacement. The loop changes from "
                    <code>"Inferring"</code>
                    " to "
                    <code>"RunningTools"</code>
                    "; the session validates the call and the adapter performs the write. The structured result updates the transcript chip while its text form becomes another "
                    <code>"Message::Tool"</code>
                    ". Round three receives that result and can answer the user."
                </P>

                <P>
                    "Thinking is now a first-class stream beside text and tool calls. "
                    <code>"ReasoningDelta"</code>
                    " opens a thinking block in the transcript. Before reply text or a tool call begins, "
                    <code>"ReasoningFinished"</code>
                    " closes it, and the UI collapses the finished trace behind a duration label. Traces are retained for the UI, sent back during the current tool-calling turn, and removed from older turns when a later user message is sent. That keeps the model's current plan intact without paying for old plans forever."
                </P>

                <Mermaid src=WRITE_FILE_DIAGRAM/>
            </Section>

            <Section title="Where We Stand" id="where-we-stand">
                <P>"Let's think about what our harness can do for now. It can only really read and write files in it's own root directory; which doesn't sound like much but it can technically write itself on the fly which is pretty futurstic. Also I don't know if you noticed, but when I asked the model weather the number was 7 it didn't make a tool call to read the file " <code>"secret_number.txt"</code> ". Some of you may already know but the model has \"memory\" which we call " <code>"context"</code> " and that's were the the model answered from. That's pretty cool right?"</P>

                <P>"It is also the reason we can \"poison\" the model's memory. I went ahead and manually changed the number to 2 in the file before asking the model weather the number was 7. And the model answered that the number was 7. Then I asked him to verify and Bonsai 2 9B (after double checking) came back with the correct answer. Although it was pretty confused by it's thinking traces"</P>

                <img
                    src=site_url("/post-imgs/harness/secret_number_read.png")
                    alt="Secret number read"
                    width="1920"
                    height="1080"
                    loading="lazy"
                    decoding="async"
                    class="w-full rounded-xl border border-zinc-800 object-cover transition duration-300 hover:scale-[1.01] motion-reduce:transition-none motion-reduce:hover:scale-100"
                />

                <P>"It may seem like something small only someone with the malicious intent of confusing the model would do. But think about it this way: in a hanress like Cursor/Codex/Claude Code you can launch dozens of subagents all running different models, all working on their separate features and if you are not careful one bad write could poison the entire agentic context. Every agent could start writing code based on a faulty assumption or a stale file."</P>

                <P>"That is one of the reasons most agentic savants are promoting the use of: " <code>"git worktrees"</code> ", " <code>"harness memory systems"</code> " and " <code>"version control"</code> " accross multiple agents at the same time. One particular example I found really interesting was Zed's " <Link href="https://delta.dev/" title="Delta" /> " which helps in keeping the context of agents and subagents in sync with a version control system that is engineered towards agentic workflows."</P>
            </Section>
        </div>
    }
    .into_any()
}
