# 🧶 Networking 101: The View from 10,000 Feet

> "The internet is just a very long wire, and we are just yelling down it."

Before we write code, we must understand the map of the territory. If you've ever wondered *how* a movie gets from Netflix's servers to your screen, this is where it starts.

## 🍰 The OSI Model (The Layer Cake)
Engineers love to split complex things into layers. The internet is no different. This is called the **OSI Model**.

Imagine you are mailing a letter.
1.  **Application (Layer 7)**: You write "Hello Mom". (This is HTTP, FTP, SSH).
2.  **Transport (Layer 4)**: You put it in an envelope and write "Urgent". (This is TCP/UDP).
3.  **Network (Layer 3)**: The post office looks at the address (Zip Code) and decides which truck to put it on. (This is IP).
4.  **Physical (Layer 1)**: The truck drives on the road. (This is the copper wire/WiFi).

**As software engineers, we live in Layer 7 and Layer 4.**

## 🔌 What is a Socket?
A **Socket** is the fundamental building block of network programming.
Think of a socket like a **Door**.

-   Your computer has an IP address (The House Address), e.g., `192.168.1.5`.
-   Your computer has thousands of Ports (Door Numbers), e.g., `80`, `443`, `3000`.

When you want to talk to another computer, you open a door (Socket) and build a tunnel to their door.

```rust
// Opening a door (Socket) in Rust
use std::net::TcpListener;
let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
```

## 📦 TCP vs UDP: The Great Debate
There are two main ways to send data across the internet.

### 1. TCP (Transmission Control Protocol)
*The Reliable Accountant.*
-   **Handshake**: "Hierarchy, are you there?" -> "Yes, I am." -> "Great, sending data." (SYN, SYN-ACK, ACK).
-   **Reliable**: If a packet is lost, TCP resends it using Sequence Numbers.
-   **Ordered**: Data arrives in the exact order it was sent.
-   **Use Case**: Web (HTTP), Email, Text Messaging.

### 2. UDP (User Datagram Protocol)
*The Fast Courier.*
-   **No Handshake**: Just throws the packet at the destination.
-   **Unreliable**: If it's lost? Too bad.
-   **Unordered**: Packets might arrive backwards.
-   **Use Case**: Live Video, Zoom calls, Gaming. (If you miss a frame in a game, you don't want to pause and wait for it; you just move to the next frame).

## 🧑‍💻 The Rust `std::net` Module
Rust's standard library provides blocking (synchronous) networking primitives.
-   `TcpListener`: Listens for incoming connections (The Server).
-   `TcpStream`: A connection between two sockets (The Pipe).
-   `UdpSocket`: Used for both sending and receiving UDP packets.

In the next module, we will write code to see this in action.
