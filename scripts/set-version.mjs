import fs from "node:fs";

const version = process.argv[2];

if (!version || !/^\d+\.\d+\.\d+$/.test(version)) {
  console.error("Usage: node scripts/set-version.mjs 0.4.2");
  process.exit(1);
}

function readJson(path) {
  return JSON.parse(fs.readFileSync(path, "utf8"));
}

function writeJson(path, data) {
  fs.writeFileSync(path, JSON.stringify(data, null, 2) + "\n");
}

// package.json
const packageJson = readJson("package.json");
packageJson.version = version;
writeJson("package.json", packageJson);

// package-lock.json
const packageLock = readJson("package-lock.json");
packageLock.version = version;

if (packageLock.packages?.[""]) {
  packageLock.packages[""].version = version;
}

writeJson("package-lock.json", packageLock);

// src-tauri/tauri.conf.json
const tauriConfig = readJson("src-tauri/tauri.conf.json");
tauriConfig.version = version;
writeJson("src-tauri/tauri.conf.json", tauriConfig);

// src-tauri/Cargo.toml
const cargoPath = "src-tauri/Cargo.toml";
let cargoToml = fs.readFileSync(cargoPath, "utf8");

const packageSection = cargoToml.match(
  /(\[package\][\s\S]*?)(?=\n\[|$)/
);

if (!packageSection) {
  console.error("Could not find [package] section in Cargo.toml");
  process.exit(1);
}

const updatedSection = packageSection[1].replace(
  /^version\s*=\s*"[^"]+"/m,
  `version = "${version}"`
);

cargoToml = cargoToml.replace(packageSection[1], updatedSection);

fs.writeFileSync(cargoPath, cargoToml);

// Update Cargo.lock
console.log(`PLAYLE version updated to ${version}`);
console.log("Updating Cargo.lock...");

import { execFileSync } from "node:child_process";

execFileSync(
  "cargo",
  ["update", "-p", "playle", "--workspace"],
  { stdio: "inherit", cwd: "src-tauri" }
);

console.log("All version files synchronized!");