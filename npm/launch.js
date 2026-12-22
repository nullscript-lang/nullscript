const { spawn } = require("node:child_process");
const { existsSync } = require("node:fs");
const { constants } = require("node:os");
const { PLATFORMS, binaryPath } = require("./platforms.js");

function launch(command) {
  const platform = `${process.platform}-${process.arch}`;
  const binary = binaryPath(platform);
  if (!PLATFORMS.includes(platform) || !existsSync(binary)) {
    console.error(
      `NullScript has no prebuilt binary for ${platform}.\n` +
        "Build it from source: cargo install --git https://github.com/nullscript-lang/nullscript",
    );
    process.exit(1);
  }
  const child = spawn(binary, process.argv.slice(2), {
    argv0: command,
    stdio: "inherit",
  });
  for (const signal of ["SIGTERM", "SIGHUP"]) {
    process.on(signal, () => child.kill(signal));
  }
  process.on("SIGINT", () => {});
  child.on("error", (error) => {
    console.error(`Cannot start NullScript: ${error.message}`);
    process.exit(1);
  });
  child.on("exit", (code, signal) => {
    process.exit(code ?? 128 + constants.signals[signal]);
  });
}

module.exports = { launch };
