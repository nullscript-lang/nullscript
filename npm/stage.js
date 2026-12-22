const { chmodSync, copyFileSync, mkdirSync } = require("node:fs");
const path = require("node:path");
const { binaryPath } = require("./platforms.js");

const target = binaryPath(`${process.platform}-${process.arch}`);
const source = path.join(__dirname, "..", "target", "release", path.basename(target));

mkdirSync(path.dirname(target), { recursive: true });
copyFileSync(source, target);
chmodSync(target, 0o755);
console.log(`Staged ${path.relative(process.cwd(), target)}`);
