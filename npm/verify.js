const { existsSync } = require("node:fs");
const { PLATFORMS, binaryPath } = require("./platforms.js");

const missing = PLATFORMS.filter((platform) => !existsSync(binaryPath(platform)));

if (missing.length > 0) {
  console.error(
    `Refusing to publish: missing binaries for ${missing.join(", ")}.\n` +
      "Publish the package produced by the release workflow instead.",
  );
  process.exit(1);
}
