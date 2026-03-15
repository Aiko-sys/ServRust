
use std::{fs, io::{BufRead, BufReader}, process::Command};
use serde::{Serialize, Deserialize};
use get_if_addrs::get_if_addrs;
use hostname;
use reqwest;

use crate::sys::{config::Settings, logger::{Level, Log, Logger}};

#[derive(Debug, Serialize)]
pub struct NetworkAddressing {
    pub private_ip_addr: String,
    pub public_ip_addr: String,
    pub default_gateway: String,
    pub hostname: String,
    pub interfaces: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct NetworkInfo {
    pub protocols: Vec<String>,
    pub open_ports: Vec<u16>,
    pub services_listening: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LocalNetwork {
    pub connected_devices: Vec<LanDevice>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LanDevice {
    pub ip: String,
    pub mac: String,
    pub manufacturer: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct NetworkDomainNameSystem {
    pub resolvers: Vec<String>,
    pub hostname_resolution_ok: bool,
}

#[derive(Debug, Serialize)]
pub struct NetworkStructure {
    pub routes: Vec<RouteEntry>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RouteEntry {
    pub destination: String,
    pub gateway: String,
    pub interface: String,
}

#[derive(Debug, Serialize)]
pub struct NetworkSecurity {
    pub firewall_rules: Vec<String>,
    pub ssh_login_attempts: u32,
    pub ports_blocked: Vec<u16>,
}
#[derive(Debug, Serialize)]
pub struct NetworkTraffic {
    pub interface: String,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
}

pub struct NetworkManager {
    pub addressing: NetworkAddressing,
    pub info: NetworkInfo,
    pub local_network: LocalNetwork,
    pub traffic: Vec<NetworkTraffic>,
    pub dns: NetworkDomainNameSystem,
    pub structure: NetworkStructure,
    pub security: NetworkSecurity,
}
pub trait NetworkControl {
    fn fetch_addressing() -> NetworkAddressing;
    fn fetch_info() -> NetworkInfo;
    fn scan_local_network() -> LocalNetwork;
    fn get_dns_info() -> NetworkDomainNameSystem;
    fn get_routing_structure() -> NetworkStructure;
    fn get_security_status() -> NetworkSecurity;
    fn get_traffic_stats() -> Vec<NetworkTraffic>;
    fn set_firewall_rule(port: u16, protocol: &str, action: &str);
    fn remove_firewall_rule(port: u16, protocol: &str);
    fn add_route(destination: &str, gateway: &str, interface: &str);
    fn remove_route(destination: &str);
}

impl NetworkControl for NetworkManager{
    fn fetch_addressing() -> NetworkAddressing {
        let hostname = hostname::get()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();

        let public_ip_addr = reqwest::blocking::get("https://api.ipify.org")
            .and_then(|res| res.text())
            .unwrap_or_else(|_| "Unknown".to_string());

        let private_ip_addr = {
            get_if_addrs()
                .ok()
                .and_then(|interfaces| {
                    interfaces.into_iter().find_map(|iface| {
                        let ip = iface.ip();
                        if ip.is_ipv4() && !ip.is_loopback() {
                            Some(ip.to_string())
                        } else {
                            None
                        }
                    })
                })
                .unwrap_or_else(|| "Unknown".to_string())
        };

        let output = Command::new("ip")
            .arg("route")
            .output()
            .ok();

        let mut default_gateway = String::from("Unknown"); 

        let binding = output.unwrap();
        let stdout = String::from_utf8_lossy(&binding.stdout);

        for line in stdout.lines() {
            if line.starts_with("default via") {
                if let Some(gateway) = line.split_whitespace().nth(2) {
                    default_gateway = gateway.to_string();
                }
            }
        }

        let interfaces = {
            let output = Command::new("ip")
                .arg("link")
                .output()
                .unwrap_or_else(|_| panic!("Failed to run `ip link`"));

            let stdout = String::from_utf8_lossy(&output.stdout);
            let mut names = Vec::new();

            for line in stdout.lines() {
                if let Some(captures) = line.split_once(": ") {
                    let name_part = captures.1;
                    if let Some(name) = name_part.split(':').next() {
                        names.push(name.trim().to_string());
                    }
                }
        }

            names
        };

        NetworkAddressing {
            private_ip_addr, 
            public_ip_addr,
            default_gateway, 
            hostname,
            interfaces
        }

    }

    fn fetch_info() -> NetworkInfo {
        let output = Command::new("ss")
            .args(["-tulnp"])
            .output()
            .expect("failed to execute ss");

        let stdout = String::from_utf8_lossy(&output.stdout);
       
        let mut protocols =  Vec::new();
        let mut ports = Vec::new();
        let mut services = Vec::new();

        for line in stdout.lines().skip(1) {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() <= 4 {continue;}
            let local_address = parts[4];
            if let Some(port_str) = local_address.split(":").last(){
                if let Ok(port) = port_str.parse::<u16>(){
                    if !ports.contains(&port){
                        ports.push(port);
                    }
                    
                    if let Some(user_protocol ) = parts.first(){
                        let protocol = user_protocol.to_string();
                        protocols.push(protocol);
                    }
                    if let Some(user_info) = parts.last(){

                        let info = user_info.to_string();
                        services.push(info);
                    }
                }
            }
        }

        NetworkInfo { 
            protocols: protocols,
            open_ports: ports,
            services_listening: services
        }
    }

    fn scan_local_network() -> LocalNetwork {       
        let settings = Settings::new();

        let output = Command::new("sudo")
            .args(["nmap", "-sn", &settings.network.ip_range.to_string()]) 
            .output()
            .expect("failed to run nmap");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut devices = Vec::new();

        let mut current_ip: Option<String> = None;
        let mut current_manufacturer: Option<String> = None;
        let mut current_mac: Option<String> = None;

        for line in stdout.lines() {
            if line.starts_with("Nmap scan report for") {
                if let Some(ip) = current_ip.take() {
                    devices.push(LanDevice {
                        ip,
                        mac: current_mac.take().unwrap_or_else(|| "Unknown".to_string()),
                        manufacturer: current_manufacturer.take(),
                    });
                }

                let rest = line.trim_start_matches("Nmap scan report for ").trim();
                if rest.contains('(') && rest.contains(')') {
                    let start = rest.find('(').unwrap();
                    let end = rest.find(')').unwrap();
                    current_ip = Some(rest[start + 1..end].trim().to_string());
                } else {
                    current_ip = Some(rest.to_string());
                }
            } else if line.contains("MAC Address:") {
                let parts: Vec<&str> = line.split("MAC Address: ").collect();
                if parts.len() > 1 {
                    let mut mac_and_manufacturer = parts[1].split_whitespace();
                    let mac = mac_and_manufacturer
                        .next()
                        .unwrap_or("Unknown")
                        .to_string();
                    

                    let manufacturer = mac_and_manufacturer
                        .collect::<Vec<&str>>()
                        .join(" "); 

                   current_mac = Some(mac);
                   current_manufacturer = Some(manufacturer);
                }
            }
        }

        if let Some(ip) = current_ip {
            devices.push(LanDevice {
                ip,
                mac: current_mac.unwrap_or_else(|| "Unknown".to_string()),
                manufacturer: Some(current_manufacturer.unwrap_or_else(|| "Unknown".to_string())),
            });
        }

        LocalNetwork { 
            connected_devices: devices
        }
    }
    
    fn get_dns_info() -> NetworkDomainNameSystem {
        
        let resolvers = match fs::read_to_string("/etc/resolv.conf"){
            Ok(content) => content
                .lines()
                .filter_map(|line|{
                    if line.starts_with("nameserver") {
                        line.split_whitespace().nth(1).map(|s| s.to_string())
                    } else{
                        None
                    }
                }
            )
            .collect(),
            Err(_) => Vec::new(),
        };

        let hostname = hostname::get()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();

        let resolution_output = Command::new("getent")
            .arg("hosts")
            .arg(&hostname)
            .output();

        let hostname_resolution_ok = match resolution_output {
            Ok(output) => output.status.success(),
            Err(_) => false
        };

        NetworkDomainNameSystem { 
            resolvers,
            hostname_resolution_ok
        }

    }

    fn get_routing_structure() -> NetworkStructure {
        let output = Command::new("ip")
            .arg("route")
            .output()
            .expect("failed to execute 'ip route'");

        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut routes = Vec::new();
        
        for line in stdout.lines(){
            let parts: Vec<&str> = line.split_whitespace().collect();

            if parts.is_empty() {
                continue;
            }

            let destination = parts[0].to_string();

            let mut gateway = "-".to_string();
            let mut interface = "-".to_string();
            let mut i = 1;
            while i < parts.len() {
                if parts[i] == "via" && i + 1 < parts.len() {
                    gateway = parts[i + 1].to_string();
                    i += 2;
                } else if parts[i] == "dev" && i + 1 < parts.len() {
                    interface = parts[i + 1].to_string();
                    i += 2;
                } else {
                    i += 1;
                }
            }
            routes.push(RouteEntry{
                destination,
                gateway,
                interface,
            });

        

        }
        NetworkStructure { routes }

    }

    fn get_security_status() -> NetworkSecurity {
        let mut firewall_rules = Vec::new();
        let _ssh_login_attempts: u32 = 0 ;
        let mut ports_blocked = Vec::new();

        let ufw_output = Command::new("sudo")
            .args(["ufw", "status", "numbered"])
            .output()
            .expect("Failed to get UFW status");

        let stdout_ufw = String::from_utf8_lossy(&ufw_output.stdout);

        for line in stdout_ufw.lines() {

            if line.trim().is_empty() || line.starts_with("Status:") || line.contains("To") {
                continue;
            }

            if line.contains("DENY") || line.contains("REJECT") || line.contains("ALLOW") {
                firewall_rules.push(line.to_string());

                if line.contains("DENY") || line.contains("REJECT") {
                    let without_index = line.splitn(2, "]").nth(1).unwrap_or("").trim();

                    if let Some(port_proto) = without_index.split_whitespace().next() {
                        if let Some(port_str) = port_proto.split('/').next() {
                            if let Ok(port) = port_str.parse::<u16>() {
                                if !ports_blocked.contains(&port){
                                    ports_blocked.push(port);
                                }
                                
                            } 
                        }
                    }
                }
            }
        }


        let ssh_output = Command::new("sudo")
            .args(["grep", "Failed password", "/var/log/auth.log"])
            .output()
            .expect("failed to execute grep Failed password /var/log/auth.log");


        let ssh_login_attempts = String::from_utf8_lossy(&ssh_output.stdout)
            .lines()
            .count() as u32;

        NetworkSecurity { 
            firewall_rules: firewall_rules,
            ssh_login_attempts: ssh_login_attempts,
            ports_blocked: ports_blocked
        }
    }

    fn get_traffic_stats() -> Vec<NetworkTraffic> {
        let file = fs::File::open("/proc/net/dev").expect("unable to open /proc/net/dev");
        let reader = BufReader::new(file);

        let mut traffics = Vec::new();

        for line in reader.lines().skip(2) {
            if let Ok(line) = line {
                if let Some((iface_part, data_part)) = line.split_once(":") {
                    let interface = iface_part.trim().to_string();
                    let fields: Vec<&str> = data_part.trim().split_whitespace().collect();

                    if fields.len() >= 16 {
                        let rx_bytes = fields[0].parse::<u64>().unwrap_or(0);
                        let tx_bytes = fields[8].parse::<u64>().unwrap_or(0);
                        traffics.push(NetworkTraffic {
                            interface,
                            rx_bytes,
                            tx_bytes
                        });
                    }
                }
            }
        }
        traffics
    }

    fn set_firewall_rule(port: u16, protocol: &str, action: &str) {
        let logger = Logger::new();
        Command::new("sudo")
            .args(["ufw", action, &format!("{}/{}", port, protocol)])
            .status()
            .expect("failed to set firewall rule");
        logger.log(Level::INFO, &format!("New firewall rule set in UFW: {}/{}", port, protocol));
    }

    fn remove_firewall_rule(port: u16, protocol: &str) {
        let logger = Logger::new();
        Command::new("sudo")
            .args(["ufw", "delete", "allow", &format!("{}/{}", port, protocol)])
            .status()
            .expect("failed to remove firewall rule");
        logger.log(Level::INFO, &format!("New firewall rule removed in UFW: {}/{}", port, protocol));
    }

    fn add_route(destination: &str, gateway: &str, interface: &str) {
        let logger = Logger::new();
        Command::new("sudo")
            .args(["ip", "route", "add", destination, "via", gateway, "dev", interface])
            .status()
            .expect("failed to add route");
        logger.log(Level::INFO, &format!("New route added in {} via {} ({})", destination, gateway, interface));
    }

    fn remove_route(destination: &str) {
        let logger = Logger::new();
        Command::new("sudo")
            .args(["ip", "route", "del", destination])
            .status()
            .expect("failed to delete route");
        logger.log(Level::INFO, &format!("Route removed: {} ", destination));
        
    }

    // Help_Urself
}