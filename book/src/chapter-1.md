# Chapter 1: The Starting Point

pirs doesn't start from an empty folder. It starts from ralph-rs, an agent loop I wrote in Rust before I picked up the pigo book. This chapter walks through what that code does today, lines it up against pigo's design, and lists what's missing. That list is the plan for the rest of Part I.

## Where pirs comes from: ralph-rs

[ralph-rs](https://github.com/gbubemismith/ralph-rs) is my own take on the Ralph loop, a technique that has been popular for a while in agentic coding. You give it a task, and it keeps calling an LLM that can use tools until the work is done or it hits a limit.

It already has the main parts of an agent:

- a **provider** that talks to Anthropic's API over HTTP and streams the reply,
- a **loop** that sends the conversation to the model and acts on its answer,
- three **tools** the model can call: `bash`, `file_read` and `file_write`.

There's one honest caveat up front: it's called ralph-rs, but right now it doesn't actually Ralph. The outer loop is written but never called. More on that below.

## The Ralph idea

A Ralph loop runs the same prompt over and over, starting from a clean slate each time. The agent forgets the conversation between runs, but its work stays on disk: the files it wrote and the code it changed. Each new run reads the project as the last one left it and carries on.

Why throw the conversation away? A long conversation fills up with old noise: failed attempts, long tool outputs, plans that no longer apply. The model pays attention to all of it and gradually drifts(*hallucinates*). A fresh conversation keeps the context small and focused, and the files on disk become the memory.

That gives ralph-rs two loops, one inside the other:

![The two loops in ralph-rs: the inner loop runs one conversation, the outer Ralph loop starts fresh ones, and the files on disk carry progress between them](images/ralph-loops.png)

- The **inner loop** is one conversation. The model replies, asks for tools, sees the results, and goes again, until it answers without asking for a tool. It's capped at 30 turns.
- The **outer loop** is the Ralph part. It throws the conversation away and starts a new one with the same task prompt.

Two kinds of prompt go into every request, and it's worth keeping them apart:

- The **system prompt** is the agent's standing instructions: who it is and how to behave. ralph-rs has a default ("You are pirs, an autonomous coding assistant… Be concise… When the task is complete say so and stop.") that you can extend or replace with `--system-prompt`. It's the same on every request.
- The **prompt** is the task itself, such as "read src/main.rs and summarize it". It's the first user message in the conversation.

The system prompt is the job description. The prompt is today's ticket.

## One command, end to end

Here's what happens when you run:

```bash
pirs run "read src/main.rs and summarize it"
```

![How one command flows through pirs: the CLI hands off to the agent loop, which talks to Claude and runs tools until the answer is done](images/one-command-simple.png)

1. **Read the command.** `cli.rs` takes your prompt and fills in defaults for everything else: the model, the number of iterations, and the timeout. It then sets up the Anthropic provider, the three tools, and a channel for sending events to the screen.
2. **Ask the model.** The agent loop sends Claude the system prompt, the conversation so far, and the list of tools. The reply streams back, and its text appears on your screen as it arrives.
3. **Run a tool.** Here, Claude asks to read `src/main.rs`. The loop runs `file_read` and adds the file's contents to the conversation. Tool requests arrive as JSON in small pieces, so the loop waits until the request is complete before running it.
4. **Ask again.** Claude now sees the file and writes the summary. It doesn't ask for another tool, so the conversation is done.
5. **Exit.** The loop finishes, the channel closes, and the display knows there's nothing left to show. The program exits.

One catch: `cli.rs` only runs this inner loop. The outer Ralph loop lives in `LoopEngine`, but nothing calls it yet.

## How it lines up with pigo

pirs already has the base of an agent: a CLI, a streaming provider, a loop and three tools. In the following chapters, I'll improve it step by step to line up with pigo's design. These are the main things currently missing:

- **Provider-neutral types.** Messages, content and events use Anthropic's format everywhere, instead of the agent's own types. *(Chapter 2)*
- **Clear start and end events for a run.** There's an event per turn, but nothing that marks the whole run. *(Chapter 2)*
- **Hooks between turns and failures as data.** One failed request ends the run, and there's no place to act between turns. *(Chapter 3)*
- **A working outer loop.** `LoopEngine` exists, but nothing calls it, and nothing checks whether the task is done. *(Chapter 3)*
- **A provider that does its own decoding.** The loop decodes Anthropic's stream itself, and there are no retries or stream timeouts. *(Chapter 4)*
- **Safer tools.** No checking of tool input against its schema, no safety check before a tool runs, and no `edit` tool. *(Chapter 5)*

Compaction, saved sessions, and the trust gate stay in Part II as reading notes.
