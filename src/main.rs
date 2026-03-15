use core::{ipc::ipc::{start_ipc_server, Cache}, sys::monitor::Monitor};
use std::{collections::HashMap, sync::{Arc, Mutex}, thread, time::Duration};

use tokio;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let monitor = Monitor::new();
    monitor.start();

    #[cfg(debug_assertions)]
    println!("[DEBUG]: monitor started");
 
    let cache = monitor.get_cache();

    start_ipc_server("/tmp/covil.sock", cache).await
}
