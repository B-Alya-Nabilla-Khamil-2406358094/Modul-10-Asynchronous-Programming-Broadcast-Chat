use futures_util::sink::SinkExt;
use futures_util::stream::StreamExt;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::error::Error;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast::{Sender, channel};
use tokio_websockets::{Message, ServerBuilder, WebSocketStream};

#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(rename_all = "lowercase")]
enum MsgTypes {
    Users,
    Register,
    Message,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
struct WebSocketMessage {
    message_type: MsgTypes,
    data_array: Option<Vec<String>>,
    data: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct MessageData {
    from: String,
    message: String,
}

type SharedUsers = Arc<Mutex<HashMap<SocketAddr, String>>>;

async fn handle_connection(
    addr: SocketAddr,
    mut ws_stream: WebSocketStream<TcpStream>,
    bcast_tx: Sender<String>,
    shared_users: SharedUsers,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let mut bcast_rx = bcast_tx.subscribe();
    println!("New connection from {addr}");

    loop {
        tokio::select! {
            incoming = ws_stream.next() => {
                match incoming {
                    Some(Ok(msg)) => {
                        if let Some(text) = msg.as_text() {
                            if let Ok(ws_msg) = serde_json::from_str::<WebSocketMessage>(text) {
                                match ws_msg.message_type {
                                    MsgTypes::Register => {
                                        if let Some(username) = ws_msg.data {
                                            println!("From {addr}: Registered as '{username}'");
                                            // Save the user's nickname
                                            let mut users = shared_users.lock().unwrap();
                                            users.insert(addr, username.clone());
                                            
                                            // Get all active user nicks
                                            let user_list: Vec<String> = users.values().cloned().collect();
                                            drop(users);
                                            
                                            // Construct the users list broadcast
                                            let users_broadcast = WebSocketMessage {
                                                message_type: MsgTypes::Users,
                                                data_array: Some(user_list),
                                                data: None,
                                            };
                                            if let Ok(serialized) = serde_json::to_string(&users_broadcast) {
                                                bcast_tx.send(serialized)?;
                                            }
                                        }
                                    }
                                    MsgTypes::Message => {
                                        if let Some(msg_content) = ws_msg.data {
                                            // Find nickname of the sender
                                            let users = shared_users.lock().unwrap();
                                            if let Some(nickname) = users.get(&addr) {
                                                println!("From {addr} ({nickname}): '{msg_content}'");
                                                // Construct the inner MessageData
                                                let msg_data = MessageData {
                                                    from: nickname.clone(),
                                                    message: msg_content,
                                                };
                                                if let Ok(serialized_msg_data) = serde_json::to_string(&msg_data) {
                                                    // Construct the outer WebSocketMessage
                                                    let message_broadcast = WebSocketMessage {
                                                        message_type: MsgTypes::Message,
                                                        data_array: None,
                                                        data: Some(serialized_msg_data),
                                                    };
                                                    if let Ok(serialized) = serde_json::to_string(&message_broadcast) {
                                                        bcast_tx.send(serialized)?;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                    Some(Err(err)) => return Err(err.into()),
                    None => {
                        println!("Client {addr} disconnected");
                        // Clean up the user from shared state
                        let mut users = shared_users.lock().unwrap();
                        users.remove(&addr);
                        let user_list: Vec<String> = users.values().cloned().collect();
                        drop(users);
                        
                        // Broadcast updated user list
                        let users_broadcast = WebSocketMessage {
                            message_type: MsgTypes::Users,
                            data_array: Some(user_list),
                            data: None,
                        };
                        if let Ok(serialized) = serde_json::to_string(&users_broadcast) {
                            let _ = bcast_tx.send(serialized);
                        }
                        return Ok(());
                    }
                }
            }
            msg = bcast_rx.recv() => {
                ws_stream.send(Message::text(msg?)).await?;
            }
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let (bcast_tx, _) = channel(16);
    let shared_users = Arc::new(Mutex::new(HashMap::new()));

    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    println!("Rust WebSocket server for YewChat — listening on port 8080");

    loop {
        let (socket, addr) = listener.accept().await?;
        let bcast_tx = bcast_tx.clone();
        let shared_users = shared_users.clone();
        tokio::spawn(async move {
            let (_req, ws_stream) = ServerBuilder::new().accept(socket).await?;
            handle_connection(addr, ws_stream, bcast_tx, shared_users).await
        });
    }
}
