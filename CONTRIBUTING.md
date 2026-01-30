# Contributing to Rust Network Programming

First off, thank you for considering contributing! 🦀

This repository is designed to be a **learning resource**. Our goal is to make networking concepts accessible, practical, and fun. Whether you're fixing a typo, improving a metaphor, or adding a whole new module, your help is welcome.

## How Can You Help?

### 1. 🐛 Fix Bugs & Typos
Did we spell "asynchronous" wrong? Did a code example panic? Please fix it! Small PRs are huge improvements.

### 2. 📝 Improve Documentation
We want our docs to read like a conversation, not a textbook.
-   Can you explain a concept more simply?
-   Can you add a diagram (Mermaid.js or ASCII)?
-   Can you add an analogy that clicked for you?

### 3. 🚀 Add New Modules
Finished the core modules? Want to teach others about:
-   **DNS**: Building a simple resolver?
-   **TLS**: Implementing a basic handshake?
-   **P2P**: Building a simple BitTorrent client?
-   **WebSockets**: Upgrading a TCP connection?

Feel free to open an Issue to discuss your idea first!

## 🛠 Project Structure
This is a Cargo Workspace.
-   `01_basics`: Standard library `std::net`.
-   `02_async_basics`: Introduction to `tokio`.
-   `03_rust_chat`: Broadcast channels and shared state.
-   `04_mini_http`: Manual HTTP parsing and thread pools/async.
-   `docs/`: The theory.

## 📦 How to Submit a PR
1.  **Fork** the repository.
2.  **Clone** your fork.
3.  **Create a Branch**: `git checkout -b my-awesome-feature`.
4.  **Make Changes**.
5.  **Test**: Run `cargo build --workspace` and `cargo test --workspace`.
6.  **Push**: `git push origin my-awesome-feature`.
7.  **Open a Pull Request**.

## 🤝 Code of Conduct
Be kind. We are all here to learn. Constructive feedback is a gift.
