const path = require("path");

module.exports = {
  uiPort: 1880,
  userDir: process.env.LUMINITOR_NODERED_USERDIR || path.join(__dirname, "userdir"),
  flowFile: process.env.LUMINITOR_NODERED_FLOWFILE || "flows.json",
  credentialSecret: "luminitor-local-demo",
  editorTheme: {
    projects: {
      enabled: false
    }
  },
  functionExternalModules: false,
  logging: {
    console: {
      level: "info",
      metrics: false,
      audit: false
    }
  }
};
