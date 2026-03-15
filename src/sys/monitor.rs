use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

use serde_json::json;

use crate::sys::{
    logger::{Level, Logger},
    metrics::{self, CollectMetrics, Metrics},
    network::{self, NetworkControl, NetworkManager},
    services::{self, ServiceControl},
};

pub struct Monitor {
    pub cache: Arc<Mutex<HashMap<String, String>>>,
    logger: Logger,
}

impl Monitor {
    pub fn new() -> Self {
        Self {
            cache: Arc::new(Mutex::new(HashMap::new())),
            logger: Logger::new(),
        }
    }

    pub fn get_cache(&self) -> Arc<Mutex<HashMap<String, String>>> {
        Arc::clone(&self.cache)
    }

    pub fn start(&self) {
        let cache_clone = Arc::clone(&self.cache);
        thread::spawn(move || Self::monitor_metrics(cache_clone));

        let cache_clone = Arc::clone(&self.cache);
        thread::spawn(move || Self::monitor_lan(cache_clone)); // to do

        let cache_clone = Arc::clone(&self.cache);
        thread::spawn(move || Self::monitor_services(cache_clone));

        let cache_clone = Arc::clone(&self.cache);
        thread::spawn(move || Self::monitor_network(cache_clone));
    }

    fn monitor_metrics(cache: Arc<Mutex<HashMap<String, String>>>) {
        let mut metrics = Metrics::new();

        loop {
            metrics.collect();

            let json = serde_json::to_string(&metrics).unwrap_or_else(|_| "{}".into());

            {
                let mut c = cache.lock().unwrap();
                c.insert("metrics".into(), json);
            }

            #[cfg(debug_assertions)]
            println!("[DEBUG]: monitor metrics ran");

            thread::sleep(Duration::from_secs(5));
        }
    }

    fn monitor_lan(cache: Arc<Mutex<HashMap<String, String>>>) {
        loop {
            let network_devices = NetworkManager::scan_local_network();
            let devices = network_devices.connected_devices;

            let json = serde_json::to_string(&devices).unwrap_or_else(|_| "[]".into());

            {
                let mut c = cache.lock().unwrap();
                c.insert("network_devices".into(), json);
            }

            #[cfg(debug_assertions)]
            println!("[DEBUG]: monitor LAN ran");

            thread::sleep(Duration::from_secs(95));
        }
    }

    fn monitor_services(cache: Arc<Mutex<HashMap<String, String>>>) {
        loop {
            let manager = services::ServiceManager::new();
            let critical = ["ssh", "ufw", "nginx", "haunter"];
            let mut service_statuses = HashMap::new();

            for &svc in &critical {
                let status = manager.status(svc);
                service_statuses.insert(svc.to_string(), format!("{:?}", status));
            }

            let json = serde_json::to_string(&service_statuses).unwrap_or_else(|_| "{}".into());

            {
                let mut c = cache.lock().unwrap();
                c.insert("critical_services".into(), json);
            }

            #[cfg(debug_assertions)]
            println!("[DEBUG]: monitor services ran");

            thread::sleep(Duration::from_secs(10));
        }
    }

    fn monitor_network(cache: Arc<Mutex<HashMap<String, String>>>) {
        loop{   
            let net_addr =  NetworkManager::fetch_addressing();
            let net_info = NetworkManager::fetch_info();
            let net_dns = NetworkManager::get_dns_info();
            let net_struc = NetworkManager:: get_routing_structure();
            let net_sec = NetworkManager:: get_security_status();
            let net_traffic = NetworkManager:: get_traffic_stats();
            
            let raw_json = json!({
                "network_adressing": net_addr,
                "network_info": net_info,
                "network_dns": net_dns,
                "network_structure": net_struc,
                "network_security": net_sec,
                "network_traffic": net_traffic

            });
            let json = serde_json::to_string(&raw_json).unwrap_or_else(|_| "{}".into());
            
            {
                let mut c = cache.lock().unwrap();
                c.insert("network_data".into(), json);
            }

            #[cfg(debug_assertions)]
            println!("[DEBUG]: monitor network ran");
            
            thread::sleep(Duration::from_secs(10));
        }
    }

    // future monitors:
    // - monitor_login_attempts()
    // - monitor_auth_log()
    // - monitor_disk_activity()
}
