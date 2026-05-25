/*!
agent-prompt-history: rolling conversation history buffer.

```rust
use agent_prompt_history::PromptHistory;
use serde_json::json;

let mut h = PromptHistory::new(10);
h.push("user", json!({"text": "hello"}));
h.push("assistant", json!({"text": "hi"}));
assert_eq!(h.len(), 2);
```
*/

use serde_json::Value;

/// A single turn in the conversation.
#[derive(Debug, Clone)]
pub struct Turn {
    pub role: String,
    pub content: Value,
}

impl Turn {
    pub fn new(role: &str, content: Value) -> Self {
        Self { role: role.to_string(), content }
    }
}

/// A rolling history of conversation turns.
pub struct PromptHistory {
    max_turns: usize,
    turns: Vec<Turn>,
}

impl PromptHistory {
    /// Create a history that keeps at most `max_turns` turns.
    pub fn new(max_turns: usize) -> Self {
        Self { max_turns, turns: Vec::new() }
    }

    /// Unlimited history.
    pub fn unlimited() -> Self {
        Self::new(usize::MAX)
    }

    /// Add a turn; evicts oldest when over capacity.
    pub fn push(&mut self, role: &str, content: Value) {
        self.turns.push(Turn::new(role, content));
        while self.max_turns < usize::MAX && self.turns.len() > self.max_turns {
            self.turns.remove(0);
        }
    }

    /// Number of turns in history.
    pub fn len(&self) -> usize {
        self.turns.len()
    }

    pub fn is_empty(&self) -> bool {
        self.turns.is_empty()
    }

    /// All turns in order.
    pub fn turns(&self) -> &[Turn] {
        &self.turns
    }

    /// Most recent `n` turns.
    pub fn last_n(&self, n: usize) -> &[Turn] {
        let start = self.turns.len().saturating_sub(n);
        &self.turns[start..]
    }

    /// All turns with `role`.
    pub fn by_role(&self, role: &str) -> Vec<&Turn> {
        self.turns.iter().filter(|t| t.role == role).collect()
    }

    /// Clear all history.
    pub fn clear(&mut self) {
        self.turns.clear();
    }

    /// Max turns setting.
    pub fn max_turns(&self) -> usize {
        self.max_turns
    }

    /// Serialize to a JSON array for sending to an LLM.
    pub fn to_messages(&self) -> Value {
        Value::Array(self.turns.iter().map(|t| {
            serde_json::json!({"role": t.role, "content": t.content})
        }).collect())
    }

    /// Serialize last `n` turns as messages.
    pub fn last_n_messages(&self, n: usize) -> Value {
        Value::Array(self.last_n(n).iter().map(|t| {
            serde_json::json!({"role": t.role, "content": t.content})
        }).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn push_and_len() {
        let mut h = PromptHistory::new(10);
        h.push("user", json!("hello"));
        h.push("assistant", json!("hi"));
        assert_eq!(h.len(), 2);
    }

    #[test]
    fn is_empty_initially() {
        let h = PromptHistory::new(10);
        assert!(h.is_empty());
    }

    #[test]
    fn evicts_oldest_when_full() {
        let mut h = PromptHistory::new(2);
        h.push("user", json!("1"));
        h.push("assistant", json!("2"));
        h.push("user", json!("3"));
        assert_eq!(h.len(), 2);
        assert_eq!(h.turns()[0].content, json!("2"));
    }

    #[test]
    fn last_n_under_len() {
        let mut h = PromptHistory::new(10);
        for i in 0..5 { h.push("user", json!(i)); }
        let last = h.last_n(3);
        assert_eq!(last.len(), 3);
        assert_eq!(last[0].content, json!(2));
    }

    #[test]
    fn last_n_over_len_returns_all() {
        let mut h = PromptHistory::new(10);
        h.push("user", json!("x"));
        assert_eq!(h.last_n(100).len(), 1);
    }

    #[test]
    fn by_role_filter() {
        let mut h = PromptHistory::new(10);
        h.push("user", json!("a"));
        h.push("assistant", json!("b"));
        h.push("user", json!("c"));
        let user_turns = h.by_role("user");
        assert_eq!(user_turns.len(), 2);
    }

    #[test]
    fn clear_empties_history() {
        let mut h = PromptHistory::new(10);
        h.push("user", json!("x"));
        h.clear();
        assert!(h.is_empty());
    }

    #[test]
    fn to_messages_format() {
        let mut h = PromptHistory::new(10);
        h.push("user", json!("hello"));
        let msgs = h.to_messages();
        assert_eq!(msgs[0]["role"], "user");
        assert_eq!(msgs[0]["content"], "hello");
    }

    #[test]
    fn last_n_messages() {
        let mut h = PromptHistory::new(10);
        h.push("user", json!("1"));
        h.push("assistant", json!("2"));
        h.push("user", json!("3"));
        let msgs = h.last_n_messages(2);
        assert_eq!(msgs.as_array().unwrap().len(), 2);
        assert_eq!(msgs[0]["content"], "2");
    }

    #[test]
    fn unlimited_does_not_evict() {
        let mut h = PromptHistory::unlimited();
        for i in 0..1000 { h.push("user", json!(i)); }
        assert_eq!(h.len(), 1000);
    }

    #[test]
    fn max_turns_one() {
        let mut h = PromptHistory::new(1);
        h.push("user", json!("a"));
        h.push("user", json!("b"));
        assert_eq!(h.len(), 1);
        assert_eq!(h.turns()[0].content, json!("b"));
    }

    #[test]
    fn object_content() {
        let mut h = PromptHistory::new(10);
        h.push("user", json!({"text": "hello", "lang": "en"}));
        assert_eq!(h.turns()[0].content["lang"], "en");
    }

    #[test]
    fn max_turns_getter() {
        let h = PromptHistory::new(7);
        assert_eq!(h.max_turns(), 7);
    }
}
