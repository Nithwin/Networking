# 🧶 Concurrency: The Art of Talking to Everyone

> "If you want to go fast, go alone. If you want to go far, go together." — Proverb

In the chat server, we hit a hard problem: **How do we make 10 people in different rooms hear the same message?**

## 🔥 The Problem: State
If Player A types "Hello", Player B needs to see it.
This implies there is a "Central Brain" (State) that knows about both Player A and Player B.

But Rust is strict. It hates shared state because shared state leads to **Race Conditions**.
*What if Player A disconnects at the exact millisecond Player B sends a message?*

## 🛡️ Approach 1: Sharing Memory (The Mutex)
Imagine a single whiteboard in the middle of the office.
-   **Mutex (Mutual Exclusion)**: Only *one* person can hold the marker at a time.
-   **Arc (Atomic Reference Counting)**: A way to let multiple threads *own* the whiteboard.

```rust
use std::sync::{Arc, Mutex};
let whiteboard = Arc::new(Mutex::new(Vec::new()));
```

**Downside**: If the office is big (10,000 users), waiting for the marker is slow. This is "Contention".

## 📡 Approach 2: Message Passing (The Radio)
Instead of sharing a whiteboard, everyone gets a Walkie-Talkie.

**Channels** allow threads to communicate by sending values, not sharing memory.
> "Do not communicate by sharing memory; share memory by communicating." — Go Lang Proverb (adopted by Rust).

### Types of Channels
1.  **MPSC (Multi-Producer, Single-Consumer)**: Many people yelling at one boss. (Logging, Metrics).
2.  **Broadcast (Multi-Producer, Multi-Consumer)**: A Radio Tower. One person speaks, everyone tunes in to hear.

In our **Chat App**, we use `tokio::sync::broadcast`.
1.  **Tx (Transmitter)**: The tower.
2.  **Rx (Receiver)**: The handheld radio.

When a client connects, we give them a Radio (`Rx`). When they type, they send it to the Tower (`Tx`), which blasts it to all other Radios.
