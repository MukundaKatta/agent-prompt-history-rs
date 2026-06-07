# agent-prompt-history

[![CI](https://github.com/MukundaKatta/agent-prompt-history-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/MukundaKatta/agent-prompt-history-rs/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A small, dependency-light **rolling history buffer** for LLM conversation turns.

When you build an agent or chat application, you usually want to keep the most
recent slice of a conversation and drop older turns once the context window
fills up. `agent-prompt-history` does exactly that: it keeps at most `N` turns,
evicts the oldest turn when the buffer is full, and serializes the buffer into
the `[{"role": ..., "content": ...}]` message format that most chat-completion
APIs expect.

- Bounded ("rolling") **or** unbounded history.
- **O(1)** eviction of the oldest turn (backed by [`VecDeque`]).
- Content is arbitrary JSON ([`serde_json::Value`]), so you can store plain
  strings or richer structured payloads.
- One dependency: `serde_json`.

[`VecDeque`]: https://doc.rust-lang.org/std/collections/struct.VecDeque.html
[`serde_json::Value`]: https://docs.rs/serde_json/latest/serde_json/enum.Value.html

## Installation

Add it to your `Cargo.toml`:

```toml
[dependencies]
agent-prompt-history = { git = "https://github.com/MukundaKatta/agent-prompt-history-rs" }
serde_json = "1"
```

## Usage

```rust
use agent_prompt_history::PromptHistory;
use serde_json::json;

fn main() {
    // Keep at most the last 4 turns of the conversation.
    let mut history = PromptHistory::new(4);

    history.push("system", json!("You are a helpful assistant."));
    history.push("user", json!("What's the capital of France?"));
    history.push("assistant", json!("Paris."));
    history.push("user", json!("And of Italy?"));
    history.push("assistant", json!("Rome."));

    // The buffer only ever holds 4 turns; the oldest ("system") was evicted.
    assert_eq!(history.len(), 4);
    assert_eq!(history.first().unwrap().role, "user");

    // Serialize for a chat-completion request.
    let messages = history.to_messages();
    // messages == [
    //   {"role": "user",      "content": "What's the capital of France?"},
    //   {"role": "assistant", "content": "Paris."},
    //   {"role": "user",      "content": "And of Italy?"},
    //   {"role": "assistant", "content": "Rome."},
    // ]
    println!("{}", serde_json::to_string_pretty(&messages).unwrap());

    // Or send only the most recent two turns.
    let recent = history.last_n_messages(2);
    assert_eq!(recent.as_array().unwrap().len(), 2);
}
```

### Unbounded history

```rust
use agent_prompt_history::PromptHistory;
use serde_json::json;

let mut history = PromptHistory::unlimited(); // never evicts
for i in 0..1000 {
    history.push("user", json!(i));
}
assert_eq!(history.len(), 1000);
```

## API

### `PromptHistory`

| Method | Description |
| --- | --- |
| `PromptHistory::new(max_turns)` | Create a history that keeps at most `max_turns` turns. |
| `PromptHistory::unlimited()` | Create an unbounded history (also `PromptHistory::default()`). |
| `push(role, content)` | Append a turn, evicting the oldest if over capacity. |
| `push_turn(turn)` | Append an already-constructed [`Turn`]. |
| `extend(iter)` | Append many turns at once. |
| `len()` / `is_empty()` | Number of stored turns / whether the buffer is empty. |
| `first()` / `last()` | Oldest / most-recent turn, if any. |
| `iter()` | Iterator over all stored turns, oldest first. |
| `turns()` | All turns as a `Vec<&Turn>`, oldest first. |
| `last_n(n)` | The most recent `n` turns. |
| `by_role(role)` | All turns matching `role`. |
| `clear()` | Remove all turns (keeps the capacity setting). |
| `max_turns()` | The configured maximum number of turns. |
| `to_messages()` | Serialize all turns to a JSON `[{"role", "content"}]` array. |
| `last_n_messages(n)` | Serialize the most recent `n` turns to the same format. |

### `Turn`

A single conversation turn:

```rust
pub struct Turn {
    pub role: String,         // e.g. "user", "assistant", "system"
    pub content: serde_json::Value,
}
```

Construct one with `Turn::new(role, content)`.

## Development

```sh
cargo build
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

## License

Licensed under the [MIT License](LICENSE).
