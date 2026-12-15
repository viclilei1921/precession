/**
 * 把应用版本同步到各个文件中。
 *
 * 会改：
 * - package.json 的 "version"
 * - src-tauri/tauri.conf.json 的 "version"（安装包版本名读这里）
 * - src-tauri/Cargo.toml 里 [package] 的 version（依赖的 version 约束不动）
 * - src-tauri/Cargo.lock 里 name = "precession" 那一条（不跑 cargo update，避免牵动依赖）
 *
 * 用法: pnpm version:set 0.2.1
 */
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

/** 仓库根目录。脚本放在 scripts/ 下，向上一级。 */
const root = join(dirname(fileURLToPath(import.meta.url)), '..');

const usage = `用法: pnpm version:set <版本>

  pnpm version:set 0.2.1

三段版本写入 package.json、tauri.conf.json、Cargo.toml 和 Cargo.lock。`;

/**
 * 打印错误并退出。
 * @param {string} message
 * @returns {never}
 */
function fail(message) {
  console.error(message);
  process.exit(1);
}

/**
 * 解析三段 semver。允许可选的 v 前缀，例如 v0.2.1。
 * 每一段必须是不含前导零的非负整数。
 * @param {string} input
 * @returns {string}
 */
function parseVersion(input) {
  const raw = input.startsWith('v') ? input.slice(1) : input;
  const parts = raw.split('.');
  if (parts.length !== 3) {
    fail('版本写成三段，例如 0.2.1');
  }
  for (const part of parts) {
    if (!/^(0|[1-9]\d*)$/.test(part)) {
      fail('每一段必须是不含前导零的非负整数');
    }
  }
  return parts.join('.');
}

/**
 * 全文件只替换一处。匹配不是恰好一次就失败，避免漏改或改到别的 version。
 * @param {string} text
 * @param {RegExp} pattern
 * @param {string} replacement
 * @param {string} label
 * @returns {string}
 */
function replaceOnce(text, pattern, replacement, label) {
  const flags = pattern.flags.includes('g') ? pattern.flags : `${pattern.flags}g`;
  const found = text.match(new RegExp(pattern.source, flags));
  if (found?.length !== 1) {
    fail(`${label} 里应恰好有一处版本，实际是 ${found?.length ?? 0} 处`);
  }
  return text.replace(pattern, replacement);
}

/**
 * 读取文件内容。
 * @param {string} relativePath
 * @returns {string}
 */
function read(relativePath) {
  return readFileSync(join(root, relativePath), 'utf8');
}

/**
 * 内容没变就不写，避免无意义地改文件时间。
 * @param {string} relativePath
 * @param {string} next
 * @returns {boolean}
 */
function writeIfChanged(relativePath, next) {
  const path = join(root, relativePath);
  const current = readFileSync(path, 'utf8');
  if (current === next) {
    return false;
  }
  writeFileSync(path, next);
  return true;
}

function run() {
  const arg = process.argv[2];
  if (!arg || process.argv.length > 3) {
    fail(usage);
  }

  const semver = parseVersion(arg);

  const targets = [
    {
      path: 'package.json',
      pattern: /^(\s*"version": ")[^"]+(")/m,
      replacement: `$1${semver}$2`
    },
    {
      path: 'src-tauri/tauri.conf.json',
      pattern: /^(\s*"version": ")[^"]+(")/m,
      replacement: `$1${semver}$2`
    },
    {
      // [package] 到下一个表头之间的 version。依赖约束是别的 version = "..."，不在这段里。
      path: 'src-tauri/Cargo.toml',
      pattern: /(^\[package\][^[]*^version = ")[^"]+(")/m,
      replacement: `$1${semver}$2`
    },
    {
      // 锁文件里每个 crate 都有 version。只改本包这一条，紧挨着 name = "precession"。
      path: 'src-tauri/Cargo.lock',
      pattern: /(name = "precession"\r?\nversion = ")[^"]+(")/,
      replacement: `$1${semver}$2`
    }
  ];

  const changed = [];
  for (const target of targets) {
    const next = replaceOnce(read(target.path), target.pattern, target.replacement, target.path);
    if (writeIfChanged(target.path, next)) {
      changed.push(target.path);
    }
  }

  if (changed.length === 0) {
    console.log(`已经是 ${semver}`);
  } else {
    console.log(`应用版本 ${semver}`);
    for (const path of changed) {
      console.log(`${path} 已写入 ${semver}`);
    }
  }

  process.exit(0);
}

run();
