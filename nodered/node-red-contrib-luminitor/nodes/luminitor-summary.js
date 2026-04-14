module.exports = function(RED) {
  function LuminitorSummaryNode(config) {
    RED.nodes.createNode(this, config);
    const node = this;

    node.on("input", function(msg, send, done) {
      try {
        const topic = String(msg.topic || "");
        const payload = msg.payload || {};
        const parts = topic.split("/");
        const site = parts.length > 1 ? parts[1] : payload.site || "unknown-site";
        const deviceId = parts.length > 2 ? parts[2] : payload.device_id || "unknown-device";
        const kind = parts.length > 3 ? parts[3] : "unknown";
        const collector = parts.length > 4 ? parts[4] : payload.collector || null;

        const summary = {
          site,
          device_id: payload.device_id || deviceId,
          kind,
          collector,
          topic,
          timestamp: payload.timestamp || Date.now(),
          state: payload.state || null,
          agent_version: payload.agent_version || null,
          config_version: payload.config_version || null,
          cpu_percent: null,
          memory_used_bytes: null,
          memory_total_bytes: null,
          disk_available_bytes: null,
          raw: payload
        };

        if (Array.isArray(payload.metrics)) {
          for (const metric of payload.metrics) {
            if (metric.metric === "cpu.usage_percent") {
              summary.cpu_percent = metric.value;
            } else if (metric.metric === "memory.used_bytes") {
              summary.memory_used_bytes = metric.value;
            } else if (metric.metric === "memory.total_bytes") {
              summary.memory_total_bytes = metric.value;
            } else if (metric.metric === "disk.available_bytes" && summary.disk_available_bytes === null) {
              summary.disk_available_bytes = metric.value;
            }
          }
        }

        msg.payload = summary;
        send(msg);
        done();
      } catch (error) {
        done(error);
      }
    });
  }

  RED.nodes.registerType("luminitor-summary", LuminitorSummaryNode);
};
