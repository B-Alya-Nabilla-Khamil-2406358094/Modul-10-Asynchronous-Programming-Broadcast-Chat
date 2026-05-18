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


## Bonus: Rust WebSocket Server for YewChat!

### How to Run:
1. Terminal 1 — Run the Rust WebSocket server (inside `chat-async` project):
   ```bash
   cargo run --bin server_yew
   ```
2. Terminal 2 — Run the YewChat development server (inside `Modul-10-Asynchronous-Programming-YewChat` project):
   ```bash
   npm start
   ```
3. Open `http://localhost:8000` to chat!

### How It Works:
- In YewChat, communication is handled via a structured JSON format. When registering, YewChat sends a JSON message of type `"register"` containing the username. When sending a message, it sends a JSON of type `"message"` containing the message string.
- Our Rust WebSocket server (`server_yew.rs`) accepts these connections, wraps them in a secure `tokio-websockets` stream, and maintains active user states concurrently using an `Arc<Mutex<HashMap<SocketAddr, String>>>`.
- **Registration**: When a client registers, the server maps their socket address to the provided username and broadcasts the updated users list as:
  `{"messageType": "users", "dataArray": ["User1", "User2", ...]}`
- **Messages**: When a client submits a message, the server fetches the sender's username from the state map, constructs the serialized `MessageData` containing `from` and `message` properties, wraps it in the outer `WebSocketMessage` structure:
  `{"messageType": "message", "data": "{\"from\":\"User1\",\"message\":\"Hello\"}"}`
  and broadcasts the JSON string to all connections via a Tokio broadcast channel.
- **Disconnection**: When a socket terminates, the connection task removes the user from the state map and broadcasts the updated active user list to all remaining clients.

![alt text](image-10.png)
![alt text](image-11.png)

### Why It Is a Successful Change:
WebSocket at the TCP layer only transmits raw text frames. In Tutorial 3, messages are serialized into JSON text. By implementing JSON deserialization and serialization directly in the Rust server using `serde` and `serde_json`, we successfully decoupled the transport layer from Node.js and enabled the server to maintain state, track usernames securely, validate schemas on the fly, and perform target broadcasts safely.

### Preference: JavaScript vs Rust Server:
I strongly prefer the **Rust version** for the following compelling reasons:
1. **Strong Type Safety**: `serde` validates JSON schemas at compile time and deserializes payloads securely, preventing runtime type coercion errors and system crashes common in dynamic languages like JavaScript.
2. **Superior Performance**: Tokio handles asynchronous network I/O with extremely high throughput and a tiny memory footprint, utilizing multithreading and zero-allocation mechanics that easily outperform Node's single-threaded event loop.
3. **Unified Ecosystem**: Using Rust for both the WASM front-end and the WebSocket back-end allows for unified tooling, shared type models/libraries, and a cohesive developer experience.
4. **Guaranteed Memory Safety**: Rust's compile-time ownership guarantees eliminate race conditions, memory leaks, and null references, making the server exceptionally stable.
