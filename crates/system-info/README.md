# rsutil-system

A compact snapshot of operating-system, host, CPU, and memory information.

## Install

~~~toml
[dependencies]
rsutil-system = "0.1.0"
~~~

## Usage

~~~rust
let info = rsutil_system::snapshot();
println!(
    "{} on {} ({} logical CPUs)",
    info.os_name.as_deref().unwrap_or("unknown OS"),
    info.host_name.as_deref().unwrap_or("unknown host"),
    info.logical_cpu_count,
);
if let Some(total) = info.total_memory_bytes {
    println!("RAM: {total} bytes");
}
~~~

Values that cannot be retrieved are represented as None; the crate does not invent fallback values. A snapshot refreshes memory information when the platform backend is available. CPU usage sampling is intentionally outside this one-shot API.

MSRV: Rust 1.95. Version: 0.1.0. License: Apache-2.0.
