use crate::providers::Message;

/// Context window management
pub struct Context {
    messages: Vec<Message>,
    max_tokens: usize,
    current_tokens: usize,
}

impl Context {
    pub fn new(max_tokens: usize) -> Self {
        Self {
            messages: Vec::new(),
            max_tokens,
            current_tokens: 0,
        }
    }

    /// Add a message, compacting if needed
    pub fn add(&mut self, message: Message) {
        // Estimate tokens (rough: 4 chars per token)
        let msg_tokens = message.content.as_ref()
            .map(|c| c.len() / 4)
            .unwrap_or(0) + 10;  // Base overhead
        
        self.messages.push(message);
        self.current_tokens += msg_tokens;
        
        // Compact if over limit
        if self.current_tokens > self.max_tokens {
            self.compact();
        }
    }

    /// Get all messages
    pub fn messages(&self) -> &[Message] {
        &self.messages
    }

    /// Clear all messages
    pub fn clear(&mut self) {
        self.messages.clear();
        self.current_tokens = 0;
    }

    /// Compact context by removing old messages
    fn compact(&mut self) {
        // Keep system messages and last N messages
        let keep_count = 10;
        
        if self.messages.len() <= keep_count {
            return;
        }
        
        let mut new_messages = Vec::new();
        
        // Keep all system messages
        for msg in &self.messages {
            if msg.role == "system" {
                new_messages.push(msg.clone());
            }
        }
        
        // Keep last N non-system messages
        let non_system: Vec<_> = self.messages.iter()
            .filter(|m| m.role != "system")
            .cloned()
            .collect();
        
        let start = non_system.len().saturating_sub(keep_count);
        new_messages.extend(non_system.into_iter().skip(start));
        
        self.messages = new_messages;
        self.recalculate_tokens();
    }

    fn recalculate_tokens(&mut self) {
        self.current_tokens = self.messages.iter()
            .map(|m| m.content.as_ref().map(|c| c.len() / 4).unwrap_or(0) + 10)
            .sum();
    }
}
