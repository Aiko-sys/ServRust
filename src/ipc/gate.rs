use serde_json::json;


use crate::ipc::ipc::Cache;
use crate::ipc::ipc::{Command, Response};
use crate::sys::network::{NetworkControl, NetworkManager, RouteEntry};
use crate::sys::services::{ServiceControl, ServiceManager};

pub async fn handle(cmd: Command, cache: Cache) -> Response {
    match cmd.command.as_str() {
        "get_network_devices" => {
            let cache_lock = cache.lock().unwrap();
            if let Some(data) = cache_lock.get("network_devices") {
                Response::ok(json!({ "cached": true, "data": data }))
            } else {
                Response::error("There's no devices found in cache")
            }
        },

        "get_network_data" => {
            let cache_lock = cache.lock().unwrap();

            if let Some(data) = cache_lock.get("network_data") {
                Response::ok(json!({"cached": true, "data": data}))
            } else{
                Response::error("There's no network data found in cache")
            }
        },

        "get_metrics" => {
            let cache_lock = cache.lock().unwrap();
            if let Some(data) = cache_lock.get("metrics") {
                Response::ok(json!({"cached": true, "data": data}))
            } else {
                Response::error("There's no metrics data found in cache")
            }
        },
        "get_services" => {
            let cache_lock = cache.lock().unwrap();
            if let Some(data) = cache_lock.get("critical_services") {
                Response::ok(json!({"cached": true, "data": data}))
            } else{
                Response::error("There's no services found in cache")
            }
        },
        "set_route" => {
           if let Some(params) = cmd.params {
                let parsed: Result<RouteEntry, _> = serde_json::from_value(params);
                match parsed {
                    Ok(p) => {
                        NetworkManager::add_route(&p.destination, &p.gateway, &p.interface);
                        Response::ok(json!({ "status": "route set", "to": p.destination, "via": p.gateway }))
                    }
                    Err(e) => Response::error(&format!("Invalid params for set_route: {}", e)),
                }
            } else {
                Response::error("Missing params for set_route")
            } 
        }, 
        "remove_route" => {
            if let Some(params) = cmd.params {
                if let Some(destination) = params.get("destination").and_then(|v| v.as_str()) {
                    NetworkManager::remove_route(destination);
                    Response::ok(json!({
                        "status": "route removed",
                        "destination": destination
                    }))
                } else {
                    Response::error("Missing 'destination' param")
                }
            } else {
                Response::error("Missing params for remove_route")
            }
        },
        "set_firewall_rule" => { 
            if let Some(params) = cmd.params {
                let rule_port: u16 = match params.get("port").and_then(|v| v.as_u64()).and_then(|p| u16::try_from(p).ok()) {
                    Some(p) => p,
                    None => return Response::error("Missing or invalid 'port' param"),
                };

                let rule_protocol: String = match params.get("protocol").and_then(|v| v.as_str()) {
                    Some(s) => s.to_string(),
                    None => return Response::error("Missing 'protocol' param"),
                };

                let rule_action: String = match params.get("action").and_then(|v| v.as_str()) {
                    Some(s) => s.to_string(),
                    None => return Response::error("Missing 'action' param"),
                };

                NetworkManager::set_firewall_rule(rule_port, &rule_protocol, &rule_action);

                Response::ok(json!(
                    {
                        "status": "firewall rule set, skipped if already existing",
                        "port": rule_port,
                        "protocol": rule_protocol,
                        "action": rule_action                         
                    }
                ))
            } else {
                Response::error("Missing params for set_firewall_rule")
            }
        },
        "remove_firewall_rule" => {
             if let Some(params) = cmd.params {
                let rule_port: u16 = match params.get("port").and_then(|v| v.as_u64()).and_then(|p| u16::try_from(p).ok()) {
                    Some(p) => p,
                    None => return Response::error("Missing or invalid 'port' param"),
                };

                let rule_protocol: String = match params.get("protocol").and_then(|v| v.as_str()) {
                    Some(s) => s.to_string(),
                    None => return Response::error("Missing 'protocol' param"),
                };
                
                NetworkManager::remove_firewall_rule(rule_port, &rule_protocol);

                Response::ok(json!(
                    {
                        "status": "firewall rule removed, skipped if it wasn't here",
                        "port": rule_port,
                        "protocol": rule_protocol                    
                    }
                ))
             } else {
                Response::error("Missing params for 'remove_firewall_rule'")
             }
        }
        "start_service" => {
            let service_manager = ServiceManager::new();
            if let Some(params) = cmd.params {
                if let Some(service) = params.get("service").and_then(|v| v.as_str()) {
                    let _ = service_manager.start(service);
                    Response::ok(json!({
                        "status": "Service started sucessfully",
                        "service": service
                    }))
                } else {
                    Response::error("Missing 'service' param")
                }
            } else {    
                Response::error("Missing params for 'start_service'")
            }
        },
        "restart_service" => {
            let service_manager = ServiceManager::new();
            if let Some(params) = cmd.params {
                if let Some(service) = params.get("service").and_then(|v| v.as_str()) {
                    let _ = service_manager.restart(service);
                    Response::ok(json!({
                        "status": "Service restarted sucessfully",
                        "service": service
                    }))
                } else {
                    Response::error("Missing 'service' param")
                }
            } else {    
                Response::error("Missing params for 'restart_service'")
            }
        },
        "stop_service" => {
            let service_manager = ServiceManager::new();
            if let Some(params) = cmd.params {
                if let Some(service) = params.get("service").and_then(|v| v.as_str()) {
                    let _ = service_manager.stop(service);
                    Response::ok(json!({
                        "status": "Service stoped sucessfully",
                        "service": service
                    }))
                } else {
                    Response::error("Missing 'service' param")
                }
            } else {    
                Response::error("Missing params for 'stop_service'")
            }
        },
        _ => Response::error("Unknown command in cybergate namespace"),
    }
}
