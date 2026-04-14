module.exports = function(RED) {
  function normalizeState(existing, payload, offlineThresholdSecs) {
    const now = Math.floor(Date.now() / 1000);
    const lastSeenAt = payload.timestamp || existing.last_seen_at || now;
    const explicitState = payload.state || existing.state || "unknown";

    if (explicitState === "offline") {
      return "offline";
    }

    if (now - lastSeenAt > offlineThresholdSecs) {
      return "offline";
    }

    return "online";
  }

  function LuminitorDeviceStateNode(config) {
    RED.nodes.createNode(this, config);
    const node = this;
    const offlineThresholdSecs = Number(config.offlineThresholdSecs || 120);

    node.on("input", function(msg, send, done) {
      try {
        const payload = msg.payload || {};
        const site = payload.site || "unknown-site";
        const deviceId = payload.device_id || "unknown-device";
        const key = `${site}/${deviceId}`;
        const globalContext = node.context().global;
        const devices = globalContext.get("luminitorDevices") || {};
        const existing = devices[key] || {
          site,
          device_id: deviceId,
          state: "unknown",
          agent_version: null,
          config_version: null,
          cpu_percent: null,
          memory_used_bytes: null,
          memory_total_bytes: null,
          disk_available_bytes: null,
          last_seen_at: null,
          last_metrics_at: null,
          last_status_at: null,
          collectors: {},
          raw: {}
        };

        const merged = {
          ...existing,
          site,
          device_id: deviceId,
          agent_version: payload.agent_version || existing.agent_version,
          config_version: payload.config_version || existing.config_version,
          last_seen_at: payload.timestamp || existing.last_seen_at || Math.floor(Date.now() / 1000),
          raw: {
            ...existing.raw,
            [payload.kind || "unknown"]: payload.raw || payload
          }
        };

        if (payload.kind === "status") {
          merged.last_status_at = payload.timestamp || Math.floor(Date.now() / 1000);
        }

        if (payload.kind === "metrics") {
          merged.last_metrics_at = payload.timestamp || Math.floor(Date.now() / 1000);
          if (payload.collector) {
            merged.collectors[payload.collector] = payload.timestamp || Math.floor(Date.now() / 1000);
          }
        }

        if (payload.cpu_percent !== null && payload.cpu_percent !== undefined) {
          merged.cpu_percent = payload.cpu_percent;
        }
        if (payload.memory_used_bytes !== null && payload.memory_used_bytes !== undefined) {
          merged.memory_used_bytes = payload.memory_used_bytes;
        }
        if (payload.memory_total_bytes !== null && payload.memory_total_bytes !== undefined) {
          merged.memory_total_bytes = payload.memory_total_bytes;
        }
        if (payload.disk_available_bytes !== null && payload.disk_available_bytes !== undefined) {
          merged.disk_available_bytes = payload.disk_available_bytes;
        }

        merged.state = normalizeState(existing, payload, offlineThresholdSecs);
        devices[key] = merged;
        globalContext.set("luminitorDevices", devices);

        msg.payload = merged;
        send(msg);
        done();
      } catch (error) {
        done(error);
      }
    });
  }

  RED.nodes.registerType("luminitor-device-state", LuminitorDeviceStateNode);
};
