//! Portable operating-system, host, CPU, and memory information.
use sysinfo::System;

/// A point-in-time snapshot of commonly needed system information.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemSnapshot {
    /// Operating-system family reported by the backend, when available.
    pub os_name: Option<String>,
    /// Operating-system release, when available.
    pub os_version: Option<String>,
    /// Kernel version, when available.
    pub kernel_version: Option<String>,
    /// Hostname, when available.
    pub host_name: Option<String>,
    /// CPU architecture.
    pub architecture: String,
    /// Number of logical CPUs available to the process.
    pub logical_cpu_count: usize,
    /// Number of physical CPU cores, when available.
    pub physical_core_count: Option<usize>,
    /// Total physical memory in bytes, when available.
    pub total_memory_bytes: Option<u64>,
    /// Available memory in bytes, when available.
    pub available_memory_bytes: Option<u64>,
}

/// Collect a best-effort snapshot. Unsupported or unavailable values are None.
pub fn snapshot() -> SystemSnapshot {
    let (total_memory_bytes, available_memory_bytes) =
        if let Ok(mut system) = System::new_all() {
            system.refresh_memory();
            (Some(system.total_memory()), Some(system.available_memory()))
        } else {
            (None, None)
        };
    SystemSnapshot {
        os_name: System::name().ok(),
        os_version: System::os_version().ok(),
        kernel_version: System::kernel_version().ok(),
        host_name: System::host_name().ok(),
        architecture: System::cpu_arch(),
        logical_cpu_count: std::thread::available_parallelism()
            .map(usize::from).unwrap_or(1),
        physical_core_count: System::physical_core_count().ok(),
        total_memory_bytes,
        available_memory_bytes,
    }
}
#[cfg(test)]
mod tests {
    use super::snapshot;
    #[test]
    fn snapshot_has_architecture_and_logical_cpu_count() {
        let info = snapshot();
        assert!(!info.architecture.is_empty());
        assert!(info.logical_cpu_count >= 1);
    }
}
