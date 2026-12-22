const path = require("node:path");

const PLATFORMS = [
  "darwin-arm64",
  "darwin-x64",
  "linux-arm64",
  "linux-x64",
  "win32-x64",
];

function binaryPath(platform) {
  const name = platform.startsWith("win32") ? "nsc.exe" : "nsc";
  return path.join(__dirname, "..", "binaries", platform, name);
}

module.exports = { PLATFORMS, binaryPath };
