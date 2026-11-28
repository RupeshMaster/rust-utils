# rsutil-system

Collects a best-effort point-in-time snapshot of operating-system, host, CPU, and memory information.

## Install

~~~toml
[dependencies]
rsutil-system = "0.1"
~~~

## Public API

`snapshot() -> SystemSnapshot` returns public fields: os_name, os_version, kernel_version, host_name (all `Option<String>`); architecture (String); logical_cpu_count (usize, fallback 1); physical_core_count (`Option<usize>`); total_memory_bytes and available_memory_bytes (`Option<u64>`).

Unavailable or unsupported metadata is None. Memory data is collected best-effort; this is a snapshot, not a continuously refreshed monitor.

## Usage

~~~rust
use rsutil_system::snapshot;

fn main() {
    let info = snapshot();
    println!("{} / {} logical CPUs", info.architecture, info.logical_cpu_count);
    if let Some(name) = info.os_name {
        println!("OS: {name}");
    }
    if let Some(total) = info.total_memory_bytes {
        println!("RAM: {total} bytes");
    }
}
~~~

## Errors and recovery

The API does not return Result and has no crate-specific error. Missing backend/OS fields are represented as None; logical CPU count falls back to one if unavailable. Check container visibility and OS permissions when values are absent. Resource values vary by platform and container limits; do not treat this snapshot as a security boundary or guaranteed capacity.
