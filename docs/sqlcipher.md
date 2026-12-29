# 数据库 SQLCipher

应用会存储敏感数据，因此本地库使用 SQLite 的加密分支 [SQLCipher](https://github.com/sqlcipher/sqlcipher)。页加密密钥是随机生成的 32 字节 DEK。用户密码只用来派生 KEK，再把 DEK 包进密钥头。

本文前半是编译环境，后半是当前代码里的库、层次和调用逻辑。

## 编译依赖

[`src-tauri/Cargo.toml`](../src-tauri/Cargo.toml) 中：

```toml
rusqlite = { version = "0.40", features = ["bundled-sqlcipher-vendored-openssl"] }
```

该 feature 会在 **编译期从源码构建 OpenSSL**，再编进 SQLCipher。因此真正需要的是：

- **C 工具链**（Windows：MSVC / Build Tools；macOS：Xcode CLT；Linux：`build-essential`）
- **Perl**（OpenSSL 的 `./Configure` 是 Perl 脚本）
- **make** 等基础构建工具（通常随上述工具链一起提供）

一般 **不必** 先单独安装一套系统 OpenSSL 再链接。缺的是能跑通 `openssl-src` 的构建环境。第一次 `pnpm app` 会编 OpenSSL，时间比较长。

### Windows 桌面

1. 安装 [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)（勾选「使用 C++ 的桌面开发」），满足 Tauri / 原生 crate 的 MSVC 要求。
2. 安装 [Strawberry Perl](https://strawberryperl.com/)（Unix 路径风格的 Perl；OpenSSL Configure 依赖它）。安装后确认 `perl` 在 PATH 中。
3. 自检后编译桌面端：

```powershell
perl -v
cl      # 或在「x64 Native Tools」终端中确认 MSVC 可用
pnpm app
```

若 `openssl-src` 报找不到 Perl / 无法 Configure，优先检查 PATH 是否指向 Strawberry 的 `perl.exe`，以及是否在正确的 MSVC 开发者环境中执行 `cargo` / `pnpm app`。

### macOS 桌面

```bash
xcode-select --install          # 若尚未安装 Command Line Tools
brew install perl pkg-config    # 建议；系统 Perl 通常也可用

which perl make clang
pnpm app
```

### Linux / WSL

```bash
sudo apt update
sudo apt install -y build-essential pkg-config perl
```

## 运行时文件

目录是 `app_data_dir/data/db/`。Tauri 的 `app.path().app_data_dir()` 提供根目录，标识符是 `com.viclilei.precession`。

| 平台    | `app_data_dir`                                                                                |
| ------- | --------------------------------------------------------------------------------------------- |
| Windows | `%APPDATA%\com.viclilei.precession`                                                           |
| macOS   | `~/Library/Application Support/com.viclilei.precession`                                       |
| Linux   | `$XDG_DATA_HOME/com.viclilei.precession`，未设置时是 `~/.local/share/com.viclilei.precession` |

| 文件                      | 作用                                                              |
| ------------------------- | ----------------------------------------------------------------- |
| `data/db/data.sqlite`     | SQLCipher 加密库。没有正确 DEK 时，文件头不是明文 SQLite 头       |
| `data/db/key.header.json` | 密钥头：盐、Argon2id 参数、被 KEK 包装的 DEK。内容是一行紧凑 JSON |
| `key.header.json.tmp`     | 写头文件时的临时稿。写完立刻改名为 `key.header.json`，平时不留    |
| `data/db/open.sqlite`     | 明文库。启动即可打开，锁定加密库时不关闭。设置和日常书库走这里    |
| `data/db/library/`        | 日常书籍文件。相对路径的根是 `data/db/`                           |

`exists` 看的是这两个正式文件：库文件或密钥头有一个存在，就算已建库。两边都没有才允许创建。

## 两把钥匙

页加密和密码包装分成两步，避免把用户密码直接交给 SQLCipher。

| 名称 | 长度    | 从哪来                      | 放在哪                                          | 用来做什么             |
| ---- | ------- | --------------------------- | ----------------------------------------------- | ---------------------- |
| DEK  | 32 字节 | 操作系统随机源              | 只在建库或解锁的调用栈里，`PRAGMA key` 之后丢掉 | SQLCipher 的页加密密钥 |
| KEK  | 32 字节 | 密码 + 盐，经 Argon2id 派生 | 用完即丢，不落盘                                | 加密 / 解密 DEK        |

开库语句是原始密钥形式：

```sql
PRAGMA key = "x'<64 位十六进制>'";
```

SQLCipher 看到 `x'...'` 就直接把这 32 字节当作页密钥，不再做自己的口令派生。口令强度由 Argon2id 负责。参数写在密钥头里，解开时按头里的 `m`、`t`、`p` 和盐重算，不必换掉已经加密的库页。

```mermaid
%%{init: { "flowchart": { "htmlLabels": false, "curve": "basis" } } }%%
flowchart TD
  pw["密码 + 盐，Argon2id 得到 KEK"] --> wrap["用 KEK 包住 DEK"]
  dek["随机 DEK"] --> wrap
  wrap --> header["key.header.json"]
  dek --> db["PRAGMA key 加密 data.sqlite，然后丢掉 DEK"]
```

KEK 只活在 `create_dek` / `decrypt_dek` 内部，不会交给开库。建库时的 DEK、盐、KEK，以及两边拼出来的十六进制密钥和 `PRAGMA` 语句，放在 `Zeroizing` 里，离开作用域时擦成 0。解开 DEK 时，临时明文缓冲在拷进 `Zeroizing<[u8; 32]>` 之后也会 `zeroize`。会话里只留 `rusqlite::Connection`。

## 引入的库

直接写在 [`src-tauri/Cargo.toml`](../src-tauri/Cargo.toml) 里、为这次加密库加上的 crate 如下。`serde` / `serde_json` 和开发依赖 `tempfile` 原来就有，这里一并说明它们现在承担的角色。

| Crate              | 版本                                               | 作用                                                                  | 为什么需要                                                                                                                                                                                              |
| ------------------ | -------------------------------------------------- | --------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `rusqlite`         | 0.40，feature `bundled-sqlcipher-vendored-openssl` | Rust 侧的 SQLite 连接、执行 SQL、读行                                 | 后端要通过一个安全的 API 打开加密库。该 feature 让 `libsqlite3-sys` 从源码编译 SQLCipher，并用 `openssl-sys` 的 `vendored` 把 OpenSSL 编进二进制。桌面安装包因此不依赖用户机器上的 OpenSSL 或 SQLCipher |
| `argon2`           | 0.6                                                | Argon2id 从密码和盐派生 32 字节 KEK                                   | 用户密码熵低。慢速、吃内存的派生让离线猜密码变贵。参数（内存、迭代、并行度、盐）写进密钥头，解开时按头里的数字重算                                                                                      |
| `chacha20poly1305` | 0.11                                               | XChaCha20-Poly1305 包装和解开 DEK                                     | 密钥头必须能落在磁盘上，又不能出现裸 DEK。认证加密保证改一个字节就解不开，并且能发现密文被掉包                                                                                                          |
| `rand`             | 0.10                                               | `SysRng::try_fill_bytes` 生成 DEK、盐和 nonce                         | 页密钥、盐、每次包装的 nonce 都要来自操作系统随机源。nonce 重复会让同一把 KEK 下的密文露出规律                                                                                                          |
| `zeroize`          | 1                                                  | `Zeroizing` / `Zeroize`，变量丢弃时把密钥字节擦成 0                   | DEK、KEK、十六进制密钥和拼出来的 `PRAGMA` 语句会留在内存里。函数返回后，这些缓冲区要被清掉                                                                                                              |
| `hex`              | 0.4                                                | 把 32 字节 DEK 编成 64 个十六进制字符                                 | SQLCipher 的原始密钥语法只接受十六进制文本。原始字节里可能有引号和 0，不能直接拼进 SQL                                                                                                                  |
| `base64`           | 0.23                                               | 盐、nonce、密文写入 JSON 前用标准 Base64 编码，读回时先 `trim` 再解码 | 密钥头是文本文件。这三样都是任意字节，放进 JSON 字符串                                                                                                                                                  |

## 代码层次

加密放在 `db_vault::crypto` 里。它只处理字节和密钥头，不知道文件路径，也不打开 SQLite。`db_vault` 负责路径、连接和会话，自己不实现 Argon2 或 XChaCha20。

```mermaid
%%{init: { "flowchart": { "htmlLabels": false, "curve": "basis" } } }%%
flowchart TB
  commands["db_vault::commands"]
  commands --> state["db_vault::state::DbState"]
  state --> crypto["db_vault::crypto"]
  state --> storage["db_vault::storage"]
  storage --> sqlcipher["rusqlite + SQLCipher"]
  storage --> headerFile["key.header.json"]
  sqlcipher --> sqliteFile["data.sqlite"]
```

1. **命令层** [`db_vault/commands.rs`](../src-tauri/src/db_vault/commands.rs) 把 IPC 转成 `DbState` 方法。
2. **会话层** [`db_vault/state.rs`](../src-tauri/src/db_vault/state.rs) 做密码规则、是否已建库、是否已解锁，并持有解开后的连接。
3. **文件层** [`db_vault/storage.rs`](../src-tauri/src/db_vault/storage.rs) 建目录、喂 `PRAGMA key`、建探针表、写密钥头。
4. **加密层** [`db_vault/crypto/`](../src-tauri/src/db_vault/crypto) 生成 DEK、派生 KEK、包装和解开。

业务表从会话层进去，不从命令层直接拿 `Connection`。入口是 `DbState::with_conn`。

建库和解锁成功后，[`db_vault/migrate.rs`](../src-tauri/src/db_vault/migrate.rs) 会按文件名顺序执行 [`src-tauri/migrations`](../src-tauri/migrations) 里的 SQLite 脚本。已执行的版本记在 `schema_migrations`，同一版本不会再跑。已落地的脚本不要改，以后改表只追加新文件。
