/*!
`agent-prompt-history` is a small, dependency-light rolling history buffer for
LLM conversation turns.

It keeps the most recent `N` turns of a conversation, evicting the oldest turn
when the buffer is full, and can serialize the buffer into the
`[{"role": ..., "content": ...}]` message format that most chat-completion APIs
expect.

# Example

```rust
use agent_prompt_history::PromptHistory;
use serde_json::json;

let mut h = PromptHistory::new(10);
h.push("user", json!({"text": "hello"}));
h.push("assistant", json!({"text": "hi"}));
assert_eq!(h.len(), 2);

// Ready to send to a chat-completion endpoint.
let messages = h.to_messages();
assert_eq!(messages[0]["role"], "user");
```
*/

use serde_json::Value;
use std::collections::VecDeque;

/// A single turn in the conversation.
#[derive(Debug, Clone, PartialEq)]
pub struct Turn {
    /// The role associated with the turn, e.g. `"user"`, `"assistant"` or
    /// `"system"`.
    pub role: String,
    /// The content of the turn. This is an arbitrary JSON value so callers can
    /// store plain strings or richer structured payloads.
    pub content: Value,
}

impl Turn {
    /// Create a new [`Turn`] from a role and content.
    pub fn new(role: &str, content: Value) -> Self {
        Self {
            role: role.to_string(),
            content,
        }
    }
}

/// A rolling history of conversation turns.
///
/// The buffer keeps at most [`max_turns`](PromptHistory::max_turns) turns. When
/// a [`push`](PromptHistory::push) would exceed that limit, the oldest turn is
/// evicted. Eviction is O(1) because turns are stored in a [`VecDeque`].
#[derive(Debug, Clone)]
pub struct PromptHistory {
    max_turns: usize,
    turns: VecDeque<Turn>,
}

impl PromptHistory {
    /// Create a history that keeps at most `max_turns` turns.
    ///
    /// A `max_turns` of `0` keeps no history at all; every [`push`] is
    /// immediately evicted.
    ///
    /// [`push`]: PromptHistory::push
    pub fn new(max_turns: usize) -> Self {
        Self {
            max_turns,
            turns: VecDeque::new(),
        }
    }

    /// Create a history with no upper bound on the number of turns.
    pub fn unlimited() -> Self {
        Self::new(usize::MAX)
    }

    /// Add a turn, evicting the oldest turn(s) when over capacity.
    pub fn push(&mut self, role: &str, content: Value) {
        self.push_turn(Turn::new(role, content));
    }

    /// Add an already-constructed [`Turn`], evicting the oldest turn(s) when
    /// over capacity.
    pub fn push_turn(&mut self, turn: Turn) {
        self.turns.push_back(turn);
        self.trim();
    }

    /// Append many turns at once, evicting as needed.
    pub fn extend<I>(&mut self, turns: I)
    where
        I: IntoIterator<Item = Turn>,
    {
        for turn in turns {
            self.push_turn(turn);
        }
    }

    /// Evict oldest turns until the buffer respects `max_turns`.
    fn trim(&mut self) {
        if self.max_turns == usize::MAX {
            return;
        }
        while self.turns.len() > self.max_turns {
            self.turns.pop_front();
        }
    }

    /// Number of turns currently stored.
    pub fn len(&self) -> usize {
        self.turns.len()
    }

    /// Returns `true` if there are no turns stored.
    pub fn is_empty(&self) -> bool {
        self.turns.is_empty()
    }

    /// An iterator over all stored turns, oldest first.
    pub fn iter(&self) -> impl Iterator<Item = &Turn> {
        self.turns.iter()
    }

    /// The oldest turn still in the buffer, if any.
    pub fn first(&self) -> Option<&Turn> {
        self.turns.front()
    }

    /// The most recently pushed turn, if any.
    pub fn last(&self) -> Option<&Turn> {
        self.turns.back()
    }

    /// All turns, oldest first, collected into a [`Vec`].
    pub fn turns(&self) -> Vec<&Turn> {
        self.turns.iter().collect()
    }

    /// The most recent `n` turns, oldest first.
    ///
    /// If `n` is larger than the number of stored turns, all turns are
    /// returned.
    pub fn last_n(&self, n: usize) -> Vec<&Turn> {
        let start = self.turns.len().saturating_sub(n);
        self.turns.iter().skip(start).collect()
    }

    /// All turns whose role equals `role`, oldest first.
    pub fn by_role(&self, role: &str) -> Vec<&Turn> {
        self.turns.iter().filter(|t| t.role == role).collect()
    }

    /// Remove all turns, leaving the capacity setting unchanged.
    pub fn clear(&mut self) {
        self.turns.clear();
    }

    /// The configured maximum number of turns.
    pub fn max_turns(&self) -> usize {
        self.max_turns
    }

    /// Serialize all turns to a JSON array of `{"role", "content"}` objects,
    /// ready to send to a chat-completion endpoint.
    pub fn to_messages(&self) -> Value {
        Self::messages_from(self.turns.iter())
    }

    /// Serialize the most recent `n` turns to a JSON array of
    /// `{"role", "content"}` objects.
    pub fn last_n_messages(&self, n: usize) -> Value {
        let start = self.turns.len().saturating_sub(n);
        Self::messages_from(self.turns.iter().skip(start))
    }

    /// Build the `[{"role", "content"}]` array from an iterator of turns.
    fn messages_from<'a, I>(turns: I) -> Value
    where
        I: Iterator<Item = &'a Turn>,
    {
        Value::Array(
            turns
                .map(|t| serde_json::json!({"role": t.role, "content": t.content}))
                .collect(),
        )
    }
}

impl Default for PromptHistory {
    /// An unbounded history, equivalent to [`PromptHistory::unlimited`].
    fn default() -> Self {
        Self::unlimited()
    }
}

impl<'a> IntoIterator for &'a PromptHistory {
    type Item = &'a Turn;
    type IntoIter = std::collections::vec_deque::Iter<'a, Turn>;

    fn into_iter(self) -> Self::IntoIter {
        self.turns.iter()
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
        for i in 0..5 {
            h.push("user", json!(i));
        }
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
    fn last_n_zero_returns_empty() {
        let mut h = PromptHistory::new(10);
        h.push("user", json!("x"));
        assert!(h.last_n(0).is_empty());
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
        for i in 0..1000 {
            h.push("user", json!(i));
        }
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
    fn max_turns_zero_keeps_nothing() {
        let mut h = PromptHistory::new(0);
        h.push("user", json!("a"));
        h.push("user", json!("b"));
        assert_eq!(h.len(), 0);
        assert!(h.is_empty());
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

    #[test]
    fn first_and_last() {
        let mut h = PromptHistory::new(10);
        assert!(h.first().is_none());
        assert!(h.last().is_none());
        h.push("user", json!("a"));
        h.push("assistant", json!("b"));
        assert_eq!(h.first().unwrap().content, json!("a"));
        assert_eq!(h.last().unwrap().content, json!("b"));
    }

    #[test]
    fn first_and_last_track_eviction() {
        let mut h = PromptHistory::new(2);
        h.push("user", json!("1"));
        h.push("user", json!("2"));
        h.push("user", json!("3"));
        // "1" evicted; window is now ["2", "3"].
        assert_eq!(h.first().unwrap().content, json!("2"));
        assert_eq!(h.last().unwrap().content, json!("3"));
    }

    #[test]
    fn push_turn_and_extend() {
        let mut h = PromptHistory::new(10);
        h.push_turn(Turn::new("user", json!("a")));
        h.extend(vec![
            Turn::new("assistant", json!("b")),
            Turn::new("user", json!("c")),
        ]);
        assert_eq!(h.len(), 3);
        assert_eq!(h.last().unwrap().content, json!("c"));
    }

    #[test]
    fn extend_respects_capacity() {
        let mut h = PromptHistory::new(2);
        h.extend((0..5).map(|i| Turn::new("user", json!(i))));
        assert_eq!(h.len(), 2);
        assert_eq!(h.first().unwrap().content, json!(3));
        assert_eq!(h.last().unwrap().content, json!(4));
    }

    #[test]
    fn iter_yields_in_order() {
        let mut h = PromptHistory::new(10);
        h.push("user", json!("a"));
        h.push("assistant", json!("b"));
        let collected: Vec<&Value> = h.iter().map(|t| &t.content).collect();
        assert_eq!(collected, vec![&json!("a"), &json!("b")]);
    }

    #[test]
    fn into_iter_for_reference() {
        let mut h = PromptHistory::new(10);
        h.push("user", json!("a"));
        h.push("user", json!("b"));
        let count = (&h).into_iter().count();
        assert_eq!(count, 2);
    }

    #[test]
    fn default_is_unlimited() {
        let h = PromptHistory::default();
        assert_eq!(h.max_turns(), usize::MAX);
    }

    #[test]
    fn turn_equality() {
        assert_eq!(Turn::new("user", json!("x")), Turn::new("user", json!("x")));
        assert_ne!(
            Turn::new("user", json!("x")),
            Turn::new("assistant", json!("x"))
        );
    }
}
