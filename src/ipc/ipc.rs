use std::{collections::HashMap, sync::{Arc, Mutex}};
use tokio::{net::{UnixListener, UnixStream}, io::{AsyncReadExt, AsyncWriteExt}};
use serde::{Serialize, Deserialize};

use crate::{ipc::gate, sys::logger::{Log, Logger, Level}};

pub type Cache = Arc<Mutex<HashMap<String, String>>>;

#[derive(Debug, Deserialize)]
pub struct Command {
    pub namespace: String,
    pub command: String,
    pub params: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct Response {
    pub status: String,
    pub data: Option<serde_json::Value>,
    pub error: Option<String>,
}

impl Response {
    pub fn ok<T: Serialize>(data: T) -> Self {
        Self {
            status: "ok".into(),
            data: Some(serde_json::to_value(data).unwrap_or(serde_json::Value::Null)),
            error: None,
        }
    }

    pub fn error(msg: &str) -> Self {
        Self {
            status: "error".into(),
            data: None,
            error: Some(msg.to_string()),
        }
    }
}

pub async fn start_ipc_server(path: &str, cache: Cache) -> std::io::Result<()> {
    let logger = Logger::new();
    if std::path::Path::new(path).exists() {
        std::fs::remove_file(path)?;
    }

    let listener = UnixListener::bind(path)?;
    println!("[IPC] Server for IPC started ({})", path);
    logger.log(Level::DEBUG, &format!("IPC Server started ({})", path));

    loop{
        let (stream, _) = listener.accept().await?;
        let cache_clone = cache.clone();
        let logger_clone = logger.clone();

        tokio::spawn(async move{
            if let Err(e) = handle_connection(stream, cache_clone).await {
                logger_clone.log(Level::ERROR, &format!("IPC Connection error: {}", e));
                eprintln!("[IPC] Connection error: {}", e);
                
            }
        });
    }
}

async fn handle_connection(mut stream: UnixStream, cache: Cache) -> std::io::Result<()> {
    let mut buffer = Vec::new();
    stream.read_to_end(&mut buffer).await?;
    #[cfg(debug_assertions)]
    println!("[IPC] Received raw: {:?}", String::from_utf8_lossy(&buffer));
    
    let cmd: Result<Command, _> = serde_json::from_slice(&buffer);
    let response = match cmd {
        Ok(command) => {
            match command.namespace.as_str() {
                "cybergate" => gate::handle(command, cache).await,
                _ => Response::error("Unkown namespace"),
            }
        }
        Err(_) => Response::error("Unknown command"),
    };

    let json = serde_json::to_vec(&response).unwrap();
    stream.write_all(&json).await?;
    Ok(())
}