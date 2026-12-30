# Introduction

[pi](https://github.com/badlogic/pi-mono) is a small, capable coding agent: you type a request, and it reads files, runs commands and edits code until the job is done. [pigo](https://github.com/smallnest/pigo) rebuilt it in Go. This book rebuilds it again, in Rust.

I'm doing this to learn how agents work under the hood and write some Rust 🦀 to keep me sane 🤣 in this AI psychosis era.

## What is an agent

An agent is an LLM, its context, and a set of tools, driven by a loop:

1. The **LLM** reads the context and decides what to do next.
2. If it needs to act, it calls a **tool**: read a file, run a command, edit code.
3. The tool's result goes back into the **context**, and the loop runs again.
4. When the LLM answers without calling a tool, the loop stops.


> [!Note] 
> This is a learning project, not production code. The design credit belongs to pi and pigo. This book rebuilds a minimal version in Rust: the agent loop, one model provider and a few tools.
