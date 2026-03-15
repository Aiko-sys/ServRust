use crate::VERSION;
use std::fs::OpenOptions;
use std::io::Write;
#[derive(Debug)]
pub enum Level {
    INFO,
    WARN,
    ERROR,
    DEBUG,
}

pub trait Log {
    fn log(&self, level: Level, msg: &str);
    fn write(&self, content: String);
}

#[derive(Debug, Clone)]
pub struct Logger {
    core_version: &'static str,
    file_path: String,
    
}

impl Logger {
    pub fn new() -> Self{
        Self {
            core_version: VERSION,
            file_path: "log/core_log.log".to_string(),

        }

    }

    pub fn with_log_file(mut self, file_path: String) -> Self{
        self.file_path = file_path;
        self

    }
}

impl Log for Logger {
    
    fn log(&self, level: Level, msg: &str){

       #[cfg(not(debug_assertions))] 
       { use chrono::Local;

        let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

        let level_str = match level {
            Level::INFO => "[INFO]",
            Level::WARN => "[WARN]",
            Level::ERROR => "[ERROR]",
            Level::DEBUG => "[DEBUG]",
        };


        let log_line = format!("[{}] {}: {} (From Covil-core@{})", timestamp, level_str, msg, &self.core_version);

        self.write(log_line);}

        #[cfg(debug_assertions)] {
            use std::{thread, time};
            println!("[{:?}]: {}", level, msg);
            thread::sleep(time::Duration::from_secs(1));
            
        }
    }
    
    fn write(&self, content: String) {

        #[cfg(not(debug_assertions))]
        {
            let path = &self.file_path;
            let mut file = match OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            {
                Ok(f) => f,
                Err(e) => {
                    eprintln!("Failed to open log file: {}", e);
                    return;
                }
            };
            
            if let Err(e) = writeln!(file, "{}", content) {
                eprintln!("Failed to write to log file: {}", e);
            }
        }
        
    }
}