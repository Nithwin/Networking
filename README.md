# 🦀 Rust Network Programming: Build the Internet from Scratch

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org)

> "What I cannot create, I do not understand." — Richard Feynman

Welcome. You are about to build the internet. Well, the important parts of it, anyway.

This repository is a **hands-on curriculum** designed to take you from raw sockets to a high-performance, multi-threaded web server. We don't just use frameworks; we build them to understand how they work.

## 🗺️ Your Journey

We have structured this into 4 core modules. Follow the [**Learning Path**](./LEARNING_PATH.md) for a guided experience.

| Module | Project | Key Concepts |
| :--- | :--- | :--- |
| **01** | **[The Basics](./01_basics)** | TCP/UDP, Sockets, `std::net`, The OSI Model |
| **02** | **[Async Rust](./02_async_basics)** | Tokio, Event Loops, Non-blocking I/O |
| **03** | **[Rust-Chat](./03_rust_chat)** | Broadcasting, Shared State (`Arc<Mutex>`), Channels |
| **04** | **[Mini-HTTP](./04_mini_http)** | HTTP 1.1 Parsing, Thread Pools, Web Servers |

## 🛠️ Getting Started

1.  **Clone the repo**:
    ```bash
    git clone https://github.com/your-username/rust-network-programming.git
    cd rust-network-programming
    ```

2.  **Check everything compiles**:
    ```bash
    cargo check --workspace
    ```

3.  **Pick a Module**:
    Navigate to `01_basics` and check the README, or follow the [Learning Path](./LEARNING_PATH.md).

## 🤝 Contributing
This project is Open Source and we love contributions! Found a typo? Want to add a module on DNS?
Check out [CONTRIBUTING.md](./CONTRIBUTING.md) to get started.

## 📚 Documentation
Theory is important. We've written "Humanized" docs to explain the *Why*, not just the *How*.
-   [Networking 101](./docs/01_networking_101.md)
-   [Async vs Sync](./docs/02_async_rust.md)
-   [Concurrency Patterns](./docs/03_concurrency.md)
-   [HTTP Anatomy](./docs/04_http_protocol.md)

---
*Happy Coding!* 🚀
