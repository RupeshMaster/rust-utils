use rsutil_system::snapshot;

#[test]
fn snapshot_contains_consistent_minimum_runtime_information() {
    let info = snapshot();
    assert!(!info.architecture.trim().is_empty());
    assert!(info.logical_cpu_count >= 1);
    if let (Some(total), Some(available)) = (info.total_memory_bytes, info.available_memory_bytes) {
        assert!(
            available <= total,
            "available memory cannot exceed total memory"
        );
    }
}
