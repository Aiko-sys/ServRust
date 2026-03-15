use std::collections::HashMap;
use sysinfo::{System, Disks};
use serde::Serialize;

pub trait CollectMetrics {
    fn collect(&mut self);
    fn get(&mut self) -> &Metrics;
}
#[derive(Serialize)]
pub struct MemoryMetrics {
    pub total_memory: u64,
    pub used_memory: u64,
    pub total_swap: u64,
    pub used_swap: u64
}

#[derive(Serialize)]
pub struct DiskMetrics {
    pub avaliable_per_disk: HashMap<String, u64>
}

#[derive(Serialize)]
pub struct CpuMetrics {
    pub usage: Vec<f32>
}

#[derive(Serialize)]
pub struct Metrics {
    pub cpu: CpuMetrics,
    pub disk: DiskMetrics,
    pub mem: MemoryMetrics
}

impl Metrics {
    pub fn new() -> Self {
        Self {
            cpu: CpuMetrics { usage: Vec::new() },
            disk: DiskMetrics { avaliable_per_disk: HashMap::new() },
            mem: MemoryMetrics {
                total_memory: 0,
                used_memory: 0,
                total_swap: 0,
                used_swap: 0,
            },
        }
    }
}

impl CollectMetrics for Metrics {
    fn collect(&mut self){
        let mut sys = System::new_all();
        
        sys.refresh_cpu_all();
        std::thread::sleep(std::time::Duration::from_millis(500));
        sys.refresh_cpu_all();

        let mut cpu_usage = Vec::new();
        for cpu in sys.cpus() {
            cpu_usage.push(cpu.cpu_usage());
        }
        self.cpu.usage = cpu_usage;

        let mut avaliable_per_disk: HashMap<String, u64> = HashMap::new();
        let disks = Disks::new_with_refreshed_list();
        for disk in disks.list() {
            avaliable_per_disk.insert(
                disk.name().to_string_lossy().into_owned(),
                disk.available_space(),
            );
        }
        self.disk.avaliable_per_disk = avaliable_per_disk;

        self.mem.total_memory = sys.total_memory();
        self.mem.used_memory = sys.used_memory();
        self.mem.total_swap = sys.total_swap();
        self.mem.used_swap = sys.used_swap();

    }

    fn get(&mut self) -> &Metrics {
        self.collect();
        self
    }
}