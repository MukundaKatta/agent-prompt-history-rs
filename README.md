# agent-prompt-history

A small, dependency-light Rust library that maintains a **rolling history buffer of LLM conversation turns**. It is designed for agent and chatbot loops where you want to keep a bounded window of the most recent messages and serialize them into the message format an LLM API expects.

## What it does

`PromptHistory` stores a sequence of `Turn`s, each with a `role` (e.g. `"user"`, `"assistant"`, `"system"`) and a `serde_json::Value` payload as its `content`. When the history exceeds its configured capacity, the oldest turns are evicted automatically, so the buffer never grows without bound.

Key features:

- **Bounded rolling buffer** — keep at most `max_turns` turns; oldest are dropped first.
- **Unbounded mode** — opt into an unlimited history when you want to keep everything.
- **Flexible content** — turn content is any `serde_json::Value`, so strings, objects, and structured payloads all work.
- **Filtering and slicing** — fetch all turns, the most recent `n`, or every turn matching a given role.
- **LLM-ready serialization** — emit the history (or just the last `n` turns) as a JSON array of `{"role", "content"}` message objects, ready to send to a model API.

## Installation

Add the crate to your `Cargo.toml`:

```toml
[dependencies]
agent-prompt-history = "0.1"
serde_json = "1"
```

## Usage

```rust
use agent_prompt_history::PromptHistory;
use serde_json::json;

// Keep at most 10 turns.
let mut history = PromptHistory::new(10);

history.push("user", json!({"text": "What's the weather?"}));
history.push("assistant", json!({"text": "Sunny and 24C."}));

assert_eq!(history.len(), 2);

// Grab the most recent turns.
let recent = history.last_n(1);
assert_eq!(recent.len(), 1);

// Filter by role.
let user_turns = history.by_role("user");
assert_eq!(user_turns.len(), 1);

// Serialize for an LLM API call.
let messages = history.to_messages();
assert_eq!(messages[0]["role"], "user");

// Or just the last N turns as messages.
let tail = history.last_n_messages(1);
assert_eq!(tail.as_array().unwrap().len(), 1);
```

When the buffer is full, the oldest turn is evicted on the next `push`:

```rust
use agent_prompt_history::PromptHistory;
use serde_json::json;

let mut history = PromptHistory::new(2);
history.push("user", json!("1"));
history.push("assistant", json!("2"));
history.push("user", json!("3")); // "1" is evicted

assert_eq!(history.len(), 2);
```

For an unbounded buffer that never evicts:

```rust
use agent_prompt_history::PromptHistory;

let history = PromptHistory::unlimited();
assert_eq!(history.max_turns(), usize::MAX);
```

## API overview

| Method | Description |
| --- | --- |
| `PromptHistory::new(max_turns)` | Create a buffer that keeps at most `max_turns` turns. |
| `PromptHistory::unlimited()` | Create an unbounded buffer. |
| `push(role, content)` | Append a turn; evicts the oldest if over capacity. |
| `len()` / `is_empty()` | Number of turns / whether the buffer is empty. |
| `turns()` | All turns in order. |
| `last_n(n)` | The most recent `n` turns. |
| `by_role(role)` | All turns matching `role`. |
| `clear()` | Remove all turns. |
| `max_turns()` | The configured capacity. |
| `to_messages()` | All turns as a JSON array of `{"role", "content"}`. |
| `last_n_messages(n)` | The last `n` turns as a JSON message array. |

## Tech stack

- **Language:** Rust (2021 edition)
- **Dependencies:** [`serde_json`](https://crates.io/crates/serde_json) for content values and message serialization

## Development

Run the test suite:

```sh
cargo test
```

Build the library:

```sh
cargo build
```

## License

Licensed under the MIT License. See the `license` field in `Cargo.toml`.
