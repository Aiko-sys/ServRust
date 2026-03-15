use std::{collections::HashMap};

use crate::sys::logger::{Level, Log, Logger};

fn run_systemctl(action: &str, service: &str) -> Result<(), String> {
    let logger = Logger::new();

    let result = std::process::Command::new("systemctl")
        .arg(action)
        .arg(service)
        .output();

    match result {
        Ok(output) if output.status.success() => {
            logger.log(Level::INFO, &format!("systemctl {} {} OK", action, service));
            Ok(())
        }
        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr).to_string();
            logger.log(Level::ERROR, &format!("systemctl {} {} FAILED: {}", action, service, stderr));
            Err(stderr)
        }
        Err(e) => {
            logger.log(Level::ERROR, &format!("Failed to run systemctl: {}", e));
            Err(e.to_string())
        }
    }
}


#[derive(Debug, Clone)]
pub enum ServiceStatus {
    Active,
    Inactive,
    Failed,
    Activating,
    Deactivating,
    Reloading,
    Unknown,
}

impl ServiceStatus{
    pub fn from_str(s: &str) -> Self {
        match s {
            "active" => Self::Active,
            "inactive" => Self::Inactive,
            "failed" => Self::Failed,
            "activating" => Self::Activating,
            "deactivating" => Self::Deactivating,
            "reloading" => Self::Reloading,
            _ => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ServiceInfo {
    pub unit: String,
    pub state: ServiceStatus,
    pub preset: String
}

pub trait ServiceControl { 
    fn list_services(&self) -> Vec<ServiceInfo>;
    fn status(&self, service: &str) -> ServiceStatus;
    fn start(&self, service: &str) -> Result<(), String>;
    fn stop(&self, service: &str) -> Result<(), String>;
    fn restart(&self, service: &str) -> Result<(), String>;
}

#[derive(Debug, Clone)]
pub struct ServiceManager {
    cache: HashMap<String, ServiceInfo>,
}

impl ServiceManager {
    pub fn new() -> Self {
        ServiceManager {
            cache: HashMap::new(),
        }
    }

    pub fn update_cache(&mut self) {
        let services = self.list_services();
        self.cache = services
            .into_iter()
            .map(|s| (s.unit.clone(), s))
            .collect();
    }
}

impl ServiceControl for ServiceManager {
    fn list_services(&self) -> Vec<ServiceInfo>{
        use std::process::Command;

        let output = Command::new("systemctl")
        .arg("list-unit-files")
        .arg("--type=service")
        .arg("--no-pager")
        .output()
        .expect("Failed to execute systemctl");

        let stdout = String::from_utf8_lossy(&output.stdout);

        let mut result = Vec::new();
        let mut started = false;

        for line in stdout.lines() {
            if line.trim().is_empty() || line.starts_with("UNIT FILE") || line.starts_with("---") {
                started = true;
                continue;
            }
            if !started {
                continue;
            }

            let parts: Vec<&str> = line.split_whitespace().collect();

            if parts.len() >= 2 {
                let unit_file = parts[0].to_string();
                let state = parts[1].to_string();
                let preset = if parts.len() >= 3 {
                    Some(parts[2].to_string())
                } else {
                    None
                };

                result.push(ServiceInfo {
                    unit: unit_file,
                    state: ServiceStatus::from_str(&state),
                    preset: preset.unwrap_or_else(|| "-".into()),
                });
            }
        }

    result
    }
    fn status(&self, service: &str) -> ServiceStatus{
        use std::process::Command;
        let output = Command::new("systemctl")
            .arg("is-active")
            .arg(service)
            .output()
            .expect("Failed to execute systemctl");

        let status = String::from_utf8_lossy(&output.stdout);
        ServiceStatus::from_str(status.trim())

    }
    fn start(&self, service: &str) -> Result<(), String>{
        run_systemctl("start", service)
    }
    fn stop(&self, service: &str) -> Result<(), String>{
        run_systemctl("stop", service)
    }
    fn restart(&self, service: &str) -> Result<(), String>{
        run_systemctl("restart", service)
    }
    
}


// Add:
// sudo visudo
// covil ALL=NOPASSWD: /bin/systemctl start *, /bin/systemctl stop *, /bin/systemctl restart *, /bin/systemctl is-active *
