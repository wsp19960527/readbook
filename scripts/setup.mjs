#!/usr/bin/env node
/**
 * First-time / fresh-clone setup for contributors.
 * Usage: pnpm setup   or   node scripts/setup.mjs
 */
import { execSync, spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { join } from "node:path";

const root = process.cwd();
const foliateVendor = join(root, "vendor", "foliate-js");

function run(cmd, opts = {}) {
  console.log(`\n> ${cmd}`);
  execSync(cmd, { stdio: "inherit", cwd: root, ...opts });
}

function tryRun(cmd) {
  try {
    return execSync(cmd, { encoding: "utf8", cwd: root }).trim();
  } catch {
    return null;
  }
}

function semverGte(a, b) {
  const pa = a.split(".").map(Number);
  const pb = b.split(".").map(Number);
  for (let i = 0; i < 3; i += 1) {
    const da = pa[i] ?? 0;
    const db = pb[i] ?? 0;
    if (da > db) return true;
    if (da < db) return false;
  }
  return true;
}

function fail(msg) {
  console.error(`\n[setup] ${msg}`);
  process.exit(1);
}

console.log("ReadBook — contributor setup\n");

const nodeVer = process.version.replace(/^v/, "");
if (!semverGte(nodeVer, "20.0.0")) {
  fail(`需要 Node.js >= 20，当前 ${process.version}。见 https://nodejs.org/`);
}

if (!tryRun("rustc --version")) {
  fail(
    "未检测到 Rust。请安装 rustup：https://rustup.rs/\n" +
      "  macOS/Linux: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh",
  );
}

if (!tryRun("cargo --version")) {
  fail("未检测到 cargo，请确认 rustup 安装完整。");
}

console.log(`Node ${process.version}`);
console.log(tryRun("rustc --version"));
console.log(tryRun("cargo --version"));

if (!existsSync(foliateVendor)) {
  console.log("\n[setup] vendor/foliate-js 缺失，正在初始化 git submodule…");
  const git = spawnSync("git", ["submodule", "update", "--init", "--recursive"], {
    stdio: "inherit",
    cwd: root,
  });
  if (git.status !== 0) {
    fail(
      "submodule 初始化失败。若你是 zip 下载的源码，请改用：\n" +
        "  git clone --recurse-submodules https://github.com/wsp19960527/readbook.git",
    );
  }
}

if (!existsSync(foliateVendor)) {
  fail("vendor/foliate-js 仍不存在，请检查 .gitmodules 与网络。");
}

console.log("\n[setup] 启用 pnpm（corepack）…");
run("corepack enable");
run("corepack prepare pnpm@10.11.0 --activate");

console.log("\n[setup] 安装依赖（含 foliate 同步）…");
run("pnpm install --frozen-lockfile");

console.log("\n[setup] 完成。接下来运行：");
console.log("  pnpm tauri dev     # 启动桌面开发版");
console.log("  pnpm test:all      # 跑全部测试");
console.log("\n可选：在应用「设置」中配置 LLM / 向量模型，或先用 Ollama 本地模式（见 README）。\n");
