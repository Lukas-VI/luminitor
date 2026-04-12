use luminitor_core::MetricRecord;

pub fn platform_metrics() -> Vec<MetricRecord> {
    Vec::new()
}

pub fn service_hint() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "Run as Windows Service using packaging/windows/install-service.ps1"
    }

    #[cfg(target_os = "linux")]
    {
        "Run as systemd service using packaging/linux/luminitor.service"
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        "Run in foreground mode"
    }
}
