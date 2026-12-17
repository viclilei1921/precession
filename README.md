# Precession

基于 **Tauri 2** + **Vite** + **React** 的跨平台应用。

定位：记录生活——通过计划、手记、成长、书库进行记录。

## 环境

通用前置条件见 [Tauri 2 前置要求](https://v2.tauri.app/zh-cn/start/prerequisites/)。下文只列本仓库额外约定。

### Node 版本管理（fnm）

官方前置要求已包含 Node。推荐使用版本管理工具 [fnm](https://github.com/schniz/fnm)，安装说明见 [fnm 安装文档](https://www.lilei1921.cn/notes/node-version-tool-fnm)。

### pnpm

包管理使用 [pnpm](https://pnpm.io/)。推荐通过 Corepack 启用：

```bash
npx get-pnpm
```

## 常用命令

```bash
# 开发
pnpm app

# 打包
pnpm build:win
pnpm build:mac

# 改版本，同步 package.json、tauri.conf.json、Cargo.toml、Cargo.lock
pnpm version:set 0.2.1

# 前后端格式化并修复
pnpm format

# 根据 app-icon.png 生成各平台图标
pnpm tauri icon ./app-icon.png
```

## 前端

### 格式化（Biome）

未使用 ESLint。配置与用法见 [Biome 文档](https://biomejs.dev/zh-cn/)，仓库配置文件为 [biome.json](./biome.json)。

```bash
# 使用 VS Code / Cursor 时，请配置工作区 settings.json（本仓库已有 .vscode/settings.json）
pnpm lint       # 检查
pnpm lint:fix  # 检查并写入修复
```

### 依赖

```bash
pnpm i          # 安装依赖
pnpm up:c       # 查看可更新包（outdated）
pnpm up:i       # 按 latest 升级依赖

# pnpm-workspace.yaml 中的 minimumReleaseAge 控制「多久之前发布的包才视为可用」；0 表示不限制
```

### React

使用 React 开发，参考 [React 文档](https://zh-hans.react.dev/)。

### 样式

使用原生 CSS Modules。样式文件中可用 kebab-case 类名，在 React 中以小驼峰引用；Vite 中已做相应配置。

## 后端

本地加密库的编译依赖、引入的库，以及后端层次和开库逻辑见 [数据库 SQLCipher](./docs/sqlcipher.md)。

### 格式化（rustfmt）

为缩小与前端代码风格的差异，对 rustfmt 做了少量调整，见 [src-tauri/.rustfmt.toml](./src-tauri/.rustfmt.toml)。

```bash
cd src-tauri
cargo fmt --check
cargo fmt

# 仓库脚本（在项目根目录）
pnpm fmt
pnpm fmt:fix
```

### 依赖（Cargo）

除原生 `cargo` 外，推荐安装 [cargo-edit](https://github.com/killercup/cargo-edit) 以便升级 `Cargo.toml` 中的版本号：

```bash
# 仅首次需要
cargo install cargo-edit

# 仅刷新 Cargo.lock（不改 Cargo.toml 版本约束）
cargo update

# 在兼容版本范围内升级（推荐流程）
cargo upgrade -n    # 预览
cargo upgrade       # 写入 Cargo.toml
cargo update
cargo check

# 跨大版本：务必逐个 crate，不要一次全部 --incompatible
cargo upgrade -n --incompatible
cargo upgrade -n --incompatible -p some_crate
cargo upgrade --incompatible -p some_crate
cargo update -p some_crate
cargo check
```

### 编译缓存

Rust 编译缓存体积较大，可按需清理：

```bash
# 清理本项目编译产物，保留 ~/.cargo 依赖缓存（常用）
cargo clean
cargo clean --profile debug
cargo clean --profile release

# 查看 / 清理全局 ~/.cargo 缓存（需安装 cargo-cache）
cargo cache
cargo cache --autoclean
```
