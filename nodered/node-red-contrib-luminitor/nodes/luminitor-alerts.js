module.exports = function(RED) {
  function toNumber(value, fallback) {
    const parsed = Number(value);
    return Number.isFinite(parsed) ? parsed : fallback;
  }

  function computeAlerts(devices, config) {
    const now = Math.floor(Date.now() / 1000);
    const alerts = [];

    for (const device of Object.values(devices)) {
      const key = `${device.site}/${device.device_id}`;
      const lastSeenAt = device.last_seen_at || 0;
      const isOffline = device.state === "offline" || (now - lastSeenAt > config.offlineThresholdSecs);

      if (isOffline) {
        alerts.push({
          id: `${key}:offline`,
          site: device.site,
          device_id: device.device_id,
          severity: "critical",
          rule: "device.offline",
          summary: `${key} is offline`,
          value: now - lastSeenAt,
          threshold: config.offlineThresholdSecs,
          updated_at: now
        });
      }

      if (device.cpu_percent !== null && device.cpu_percent !== undefined && device.cpu_percent >= config.cpuWarnPercent) {
        alerts.push({
          id: `${key}:cpu`,
          site: device.site,
          device_id: device.device_id,
          severity: "warning",
          rule: "cpu.usage_percent",
          summary: `${key} CPU usage is high`,
          value: device.cpu_percent,
          threshold: config.cpuWarnPercent,
          updated_at: now
        });
      }

      if (device.memory_used_bytes && device.memory_total_bytes) {
        const usagePercent = device.memory_total_bytes > 0 ? (device.memory_used_bytes / device.memory_total_bytes) * 100 : 0;
        if (usagePercent >= config.memoryWarnPercent) {
          alerts.push({
            id: `${key}:memory`,
            site: device.site,
            device_id: device.device_id,
            severity: "warning",
            rule: "memory.used_percent",
            summary: `${key} memory usage is high`,
            value: Number(usagePercent.toFixed(2)),
            threshold: config.memoryWarnPercent,
            updated_at: now
          });
        }
      }

      if (device.disk_available_bytes !== null && device.disk_available_bytes !== undefined && device.disk_available_bytes <= config.diskMinBytes) {
        alerts.push({
          id: `${key}:disk`,
          site: device.site,
          device_id: device.device_id,
          severity: "warning",
          rule: "disk.available_bytes",
          summary: `${key} disk free space is low`,
          value: device.disk_available_bytes,
          threshold: config.diskMinBytes,
          updated_at: now
        });
      }
    }

    return alerts;
  }

  function LuminitorAlertsNode(config) {
    RED.nodes.createNode(this, config);
    const node = this;
    const resolved = {
      offlineThresholdSecs: toNumber(config.offlineThresholdSecs || process.env.LUMINITOR_OFFLINE_THRESHOLD_SECS, 120),
      cpuWarnPercent: toNumber(config.cpuWarnPercent || process.env.LUMINITOR_ALERT_CPU_PERCENT, 85),
      memoryWarnPercent: toNumber(config.memoryWarnPercent || process.env.LUMINITOR_ALERT_MEMORY_PERCENT, 90),
      diskMinBytes: toNumber(config.diskMinBytes || process.env.LUMINITOR_ALERT_DISK_MIN_BYTES, 2147483648),
      recomputeIntervalSecs: toNumber(config.recomputeIntervalSecs || process.env.LUMINITOR_ALERT_RECOMPUTE_SECS, 15)
    };

    const globalContext = node.context().global;

    function recompute() {
      const devices = globalContext.get("luminitorDevices") || {};
      const alerts = computeAlerts(devices, resolved);
      globalContext.set("luminitorAlerts", alerts);
      globalContext.set("luminitorAlertConfig", resolved);
      node.status({
        fill: alerts.length > 0 ? "yellow" : "green",
        shape: alerts.length > 0 ? "ring" : "dot",
        text: `${alerts.length} active`
      });
      return alerts;
    }

    const timer = setInterval(recompute, Math.max(5, resolved.recomputeIntervalSecs) * 1000);
    recompute();

    node.on("input", function(msg, send, done) {
      try {
        const alerts = recompute();
        msg.payload = {
          device: msg.payload,
          alerts
        };
        send(msg);
        done();
      } catch (error) {
        done(error);
      }
    });

    node.on("close", function() {
      clearInterval(timer);
    });
  }

  RED.nodes.registerType("luminitor-alerts", LuminitorAlertsNode);
};
