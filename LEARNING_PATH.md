# 🎓 Learning Path: From Zero to Network Engineer

Welcome to the curriculum! This path is designed to take you from "How do I send a byte?" to "I built a web server".

## Phase 1: The Plumbing (Synchronous)
**Goal**: Understand the raw mechanics of the internet.
-   [ ] **Theory**: Read [Networking 101](./docs/01_networking_101.md). Understand that "The Internet" is just cables and agreements (Protocols).
-   [ ] **Practice**: Run the `tcp_echo_server` and `client` in `01_basics`.
-   [ ] **Challenge**: Modify the client to send user input (stdin) instead of a hardcoded string.

## Phase 2: The Speed (Asynchronous)
**Goal**: Handle thousands of connections without melting your CPU.
-   [ ] **Theory**: Read [Async Rust](./docs/02_async_rust.md). The "Coffee Shop" analogy.
-   [ ] **Practice**: Run the `async_echo_server` in `02_async_basics`.
-   [ ] **Challenge**: Add a 1-second delay (`tokio::time::sleep`) to the server response. See how it handles multiple clients simultaneously vs the synchronous version.

## Phase 3: The Chat Room (Concurrency)
**Goal**: Manage shared state. How do different connections talk to each other?
-   [ ] **Theory**: Read [Concurrency & Messages](./docs/03_concurrency.md). Mutexes vs Channels.
-   [ ] **Practice**: Run the `rust-chat` in `03_rust_chat`. Connect with 3 different terminals.
-   [ ] **Challenge**: Add a `/quit` command that disconnects a user cleanly.

## Phase 4: The Web (Application Layer)
**Goal**: Speak the language of the browser.
-   [ ] **Theory**: Read [HTTP Protocol](./docs/04_http_protocol.md).
-   [ ] **Practice**: Run `mini-http` in `04_mini_http`. Visit it in Chrome/Firefox.
-   [ ] **Challenge**: Add support for a new route: `/status` that returns a JSON response `{"status": "ok"}`.

## 🚀 What's Next? (Advanced Challenges)
Once you finish the core modules, try these:
1.  **File Server**: Modify `mini-http` to serve actual files from a directory (security warning: be careful with paths!).
2.  **Load Balancer**: Build a proxy that accepts connections and round-robins them to 2 different backend servers.
3.  **Chat Rooms**: Update `rust-chat` to support different rooms (e.g., `/join #general`).
