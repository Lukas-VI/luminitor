const path = require("path");

module.exports = {
  uiPort: 1880,
  userDir: path.join(__dirname, "userdir"),
  flowFile: "flows.json",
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
