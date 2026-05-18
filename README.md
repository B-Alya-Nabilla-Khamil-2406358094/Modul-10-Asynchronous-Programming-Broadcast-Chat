## Experiment 2.1: Original code, and how it run

### How to run:
1. Terminal 1: `cargo run --bin server`
2. Terminal 2, 3, 4: `cargo run --bin client` (each in separate terminal)

### Screenshot:
server
![alt text](image.png)
![alt text](image-1.png)
![alt text](image-2.png)
![alt text](image-3.png)

### What happens when typing text in clients:
When a client connects, the server immediately sends "Welcome to chat! Type a message".
When any client types a message and presses Enter, the client sends it via WebSocket
to the server. The server receives the message, prints it with the sender address
on the server terminal, then calls bcast_tx.send() to broadcast to ALL subscribers.
Every connected client has a bcast_rx receiver and will receive the broadcasted
message via the tokio::select! loop, then print "From server: <message>". This
means all clients including the sender see every message — a true broadcast chat.
The tokio::select! macro handles both reading from stdin and receiving broadcasts
concurrently without blocking either task.