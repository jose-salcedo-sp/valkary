use crate::{CodeExcerpt, Mermaid, P, Post, Section, TocSection};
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
    Session->>Tools: Complete new contents
    Tools->>Disk: Temp file, sync, rename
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

const WRITE_TARGET_EXCERPT: &str = r#"let joined = self.root.join(requested);
let mut existing = joined.as_path();
let mut target = loop {
    match existing.canonicalize() {
        Ok(resolved) => break resolved,
        Err(error) if error.kind() == NotFound => {
            missing.push(existing.file_name()?);
            existing = existing.parent()?;
        }
        Err(error) => return Err(error),
    }
};

target.starts_with(&self.root).then_some(target)"#;

const ATOMIC_WRITE_EXCERPT: &str = r#"let mut file = OpenOptions::new()
    .write(true)
    .create_new(true)
    .open(temp)?;
file.write_all(contents.as_bytes())?;
if let Some(permissions) = permissions {
    file.set_permissions(permissions)?;
}
file.sync_all()?;
drop(file);
fs::rename(temp, target)"#;

const CONTRACT_EXCERPT: &str = r#"contract::creates_then_overwrites(&FsTools::new(root)?);
contract::creates_then_overwrites(&MemoryTools::default());

contract::creates_parent_directories(tools);
contract::rejects_escapes(tools);
contract::rejects_contents_over_default_limit(tools);"#;

const STEP_CLASS: &str = "font-semibold text-zinc-100";
const TODO_CLASS: &str =
    "my-5 rounded-lg border border-amber-700/60 bg-amber-950/30 px-4 py-3 text-amber-100";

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
            title: "A Safe Write",
        },
        TocSection {
            id: "agent-loop",
            title: "Back Through the Agent Loop",
        },
        TocSection {
            id: "testing",
            title: "Testing Both Sides",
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
                ", but giving a model write access means the boring details are the feature: what it may write, how a failed write behaves, and what the next model request learns about the result."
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

                <div class=TODO_CLASS>
                    <strong>"TODO (real run): "</strong>
                    "Replace this callout with a screenshot and the prompt, model, context usage, number of rounds, and exact read/write chip numbers from a real Bonsai 2 9B run. The available screenshot uses the offline fake provider, so it is not evidence of the local model's behavior."
                </div>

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
                    "Replacement creates another risk: a model can omit code it did not know was there. Both the tool description and the default system prompt say to read an existing file before rewriting it, send the complete contents, and never send a diff, excerpt, or "
                    <code>"..."</code>
                    " placeholder. This is guidance, not a lock. The executor does not keep a version from the read and compare it at write time, so another process can still change the file between those calls."
                </P>

                <div class=TODO_CLASS>
                    <strong>"TODO (author's opinion): "</strong>
                    "Add why this simplicity-versus-token-cost trade-off feels right for the way you want to use Bonsai 2 9B, after trying it on your own files."
                </div>
            </Section>

            <Section title="A Safe Write" id="safe-write">
                <P>
                    <span class=STEP_CLASS>"1. Stay inside the workspace. "</span>
                    "The adapter starts from the canonical workspace root. For a write target that does not exist yet, it walks upward until it finds an existing ancestor, canonicalizes that ancestor, and then adds the missing plain path components back. The final target must still start with the workspace root. That rejects an absolute path outside the root, a "
                    <code>".."</code>
                    " escape, and a symlink whose existing ancestor points outside. It can still create missing parent directories for a valid path."
                </P>
                <CodeExcerpt code=WRITE_TARGET_EXCERPT/>

                <P>
                    <span class=STEP_CLASS>"2. Check before touching the target. "</span>
                    "The complete contents are measured first and rejected when they exceed the 256 KiB write limit. A target that is already a directory is rejected too. If the target is an existing file, the adapter saves its permissions before writing anything."
                </P>

                <P>
                    <span class=STEP_CLASS>"3. Replace, do not stream into place. "</span>
                    "The adapter creates a uniquely named temporary file in the target directory with "
                    <code>"create_new"</code>
                    ", writes every byte, applies the old permissions on an overwrite, calls "
                    <code>"sync_all"</code>
                    ", closes the handle, and renames the temp file over the target. A reader sees the old file or the new file rather than a half-written file. If any step fails, the adapter makes a best-effort attempt to remove its temp file and returns a typed error to the model."
                </P>
                <CodeExcerpt code=ATOMIC_WRITE_EXCERPT/>

                <P>
                    "This is atomic replacement at the file level. The implementation does not sync the parent directory after the rename, so it does not claim stronger crash-durability guarantees than the code provides."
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

            <Section title="Testing Both Sides" id="testing">
                <P>
                    "The real filesystem and the fake are different adapters behind the same "
                    <code>"ToolExecutor"</code>
                    " port, so the important behavior is written once as a contract suite and run against both. The contract creates and overwrites a file, creates missing parent directories, rejects workspace escapes, and enforces the default size limit."
                </P>
                <CodeExcerpt code=CONTRACT_EXCERPT/>

                <P>
                    <code>"FsTools"</code>
                    " then adds tests for behavior only a disk can prove: no leftover temp files after a successful replacement, a configurable limit, directory targets, absolute paths outside the root, symlink escapes, and permission preservation on Unix. "
                    <code>"MemoryTools"</code>
                    " stores files behind a shared "
                    <code>"Arc<Mutex<...>>"</code>
                    ", normalizes paths lexically, and lets a test inspect the file after the session finishes."
                </P>

                <P>
                    "Finally, the session test scripts the complete turn: "
                    <code>"read_file"</code>
                    ", then "
                    <code>"write_file"</code>
                    ", then a final answer. It checks the fake's new contents, the emitted "
                    <code>"FileWrite"</code>
                    ", all three model requests, and both tool results. That is the useful boundary for the feature. The same loop is tested without opening a window, while the adapter contract keeps the fake honest enough that those tests still describe the real tool."
                </P>
            </Section>
        </div>
    }
    .into_any()
}
