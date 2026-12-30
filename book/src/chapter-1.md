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

1. **Parse the command line.** `clap` reads the input (`cli.rs`). `run` is the only subcommand doing work here. The prompt is a positional argument, and everything else is a flag with a default: model `claude-haiku-4-5`, 10 iterations, a 30-minute timeout. The API key comes from `ANTHROPIC_API_KEY`.
2. **Build the configuration.** `Config::try_from` turns the parsed arguments into a `Config` (`config.rs`). If the prompt is a path to a `.md` file, it reads the file. It uses the current folder as the working directory and assembles the final system prompt.
3. **Set up the pieces.** `cli.rs` creates the `AnthropicProvider` (the only provider), registers the three standard tools, and opens an unbounded `mpsc` channel for events: many senders, one receiver.
4. **Start the display.** The receiving end goes to `run_display`, which runs as its own tokio task. The agent sends events (text, tool calls, token counts) and never waits for the terminal to draw them. Sending on an unbounded channel never blocks.
5. **Run the inner loop.** `run_agentic_loop` creates a fresh `Conversation` holding the prompt, then takes turns. Each turn builds a `ChatRequest` with the system prompt, the whole conversation so far and the tool list, and streams the reply through `run_turn`.
6. **Assemble the reply.** Claude's reply is a list of content blocks, such as a text block followed by a tool-use block, and each block arrives in fragments. `BlockBuilder` puts them back together:
   - **Text** goes to the screen straight away as `TextDelta` events. Any fragment of text is still readable on its own.
   - **Tool input** is JSON, and a fragment like `{"pa` isn't valid JSON. So the pieces are joined into a string and parsed only when the stream says the block is complete.
7. **Run the tools.** If the stop reason is `ToolUse`, the loop runs each requested tool, one at a time. It sends `ToolCallStart` and `ToolCallComplete` events, then adds the results to the conversation as a user message, with one `tool_result` per tool call so the model can match them up.
8. **Go again, or stop.** The model now sees the file's contents and decides what to do next. Here it writes the summary, which streams to the screen, and ends its turn without asking for a tool. The inner loop returns.
9. **Shut down.** When `run_agentic_loop` returns, its sender is dropped. With no senders left, the channel closes, `run_display` sees the end of the stream and stops, `cli.rs` stops waiting for it, and the program exits. The channel closing *is* the shutdown signal.

`cli.rs` calls `run_agentic_loop` directly, so step 5 is the whole run. The outer Ralph loop lives in `LoopEngine` (`core/loop_engine.rs`), but nothing calls it yet. Even if it ran, it would keep going until it ran out of iterations, because nothing checks whether the task is actually done.

## How it lines up with pigo

pirs already has the base of an agent: a CLI, a streaming provider, a loop and three tools. In the following chapters, I'll improve it step by step to line up with pigo's design. These are the main things currently missing:

- **Provider-neutral types.** Messages, content and events use Anthropic's format everywhere, instead of the agent's own types. *(Chapter 2)*
- **Clear start and end events for a run.** There's an event per turn, but nothing that marks the whole run. *(Chapter 2)*
- **Hooks between turns and failures as data.** One failed request ends the run, and there's no place to act between turns. *(Chapter 3)*
- **A working outer loop.** `LoopEngine` exists, but nothing calls it, and nothing checks whether the task is done. *(Chapter 3)*
- **A provider that does its own decoding.** The loop decodes Anthropic's stream itself, and there are no retries or stream timeouts. *(Chapter 4)*
- **Safer tools.** No checking of tool input against its schema, no safety check before a tool runs, and no `edit` tool. *(Chapter 5)*

Compaction, saved sessions, and the trust gate stay in Part II as reading notes.
