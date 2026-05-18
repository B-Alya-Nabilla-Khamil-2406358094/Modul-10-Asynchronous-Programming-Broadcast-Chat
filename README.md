# Experiment 2

## 2.1 Original Code and How It Runs

### How to Run
1. Open Terminal 1:
   ```bash
   cargo run --bin server
   ```

2. Open Terminal 2, 3, and 4:
   ```bash
   cargo run --bin client
   ```

Each client must be run in a separate terminal.

---

### Screenshot
![alt text](image.png)

![alt text](image-1.png)

![alt text](image-2.png)

![alt text](image-3.png)

---

### What Happens When Typing Text in Clients
When a client connects, the server immediately sends:

```text
Welcome to chat! Type a message
```

When any client types a message and presses Enter, the client sends it via
WebSocket to the server.

The server receives the message, prints it together with the sender address
on the server terminal, then calls `bcast_tx.send()` to broadcast the message
to all subscribers.

Every connected client has a `bcast_rx` receiver and receives the broadcasted
message via the `tokio::select!` loop, then prints:

```text
From server: <message>
```

This means all clients, including the sender, can see every message —
creating a true broadcast chat system.

The `tokio::select!` macro handles both:
- reading from stdin
- receiving broadcast messages

concurrently without blocking either task.

---

## 2.2 Modifying Port

### Files Modified
1. `src/bin/server.rs`
   - `TcpListener::bind` changed from:
   ```rust
   127.0.0.1:2000
   ```
   to:
   ```rust
   127.0.0.1:8080
   ```

2. `src/bin/client.rs`
   - WebSocket URI changed from:
   ```rust
   ws://127.0.0.1:2000
   ```
   to:
   ```rust
   ws://127.0.0.1:8080
   ```

---

### Why Both Files Must Be Changed
Since WebSocket is a connection-based protocol, both the server and client
must use the same port number.

The server listens on a specific port, and the client must connect to that
exact port. If only one side is changed, the client attempts to connect to
a port where no server is listening, resulting in a connection refused error.

Both files use the same WebSocket protocol prefix:

```text
ws://
```

This is the WebSocket protocol defined in RFC 6455.

The protocol works by first performing an HTTP upgrade handshake, then
switching to a persistent full-duplex WebSocket connection.

---

## 2.3 Small Changes — Adding IP and Port

### Modification
In `src/bin/server.rs`, the broadcast message was changed from sending raw
message text into a formatted string:

```rust
format!("{addr}: {msg}")
```

before calling:

```rust
bcast_tx.send()
```

---

### Screenshot
![alt text](image-4.png)

![alt text](image-5.png)

![alt text](image-7.png)

---

### Client Output Example
```text
From server: 127.0.0.1:52341: hello everyone
From server: 127.0.0.1:52342: hi there
```

---

### Explanation
The `addr: SocketAddr` is already available in `handle_connection()`
because it is passed from `listener.accept()` in `main()`.

By prepending it using:

```rust
format!("{addr}: {msg}")
```

before broadcasting, every client can now see which IP address and port
number sent each message.

This works because each TCP connection has a unique source port assigned
by the operating system, making `addr` a unique identifier for every
client connection.

Therefore, no login or username system is needed for this basic identification.