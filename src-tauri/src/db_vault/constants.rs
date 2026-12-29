/// 用户数据目录（相对应用本地数据目录）
pub(super) const DATA_DIR: &str = "data";

/// 数据库目录（相对用户数据目录）
pub(super) const DB_DIR: &str = "db";

/// SQLCipher 库文件
pub(super) const DB_SQLITE: &str = "data.sqlite";

/// DEK 包裹头（与 sqlite 成对）
pub(super) const DB_HEADER: &str = "key.header.json";

/// 写头文件时的临时文件
pub(super) const DB_HEADER_TMP: &str = "key.header.json.tmp";

/// 探针键
pub(super) const PROBE_KEY: &str = "ok";

/// 探针值。开库后读回这一行，确认密钥和表结构都有效。
pub(super) const PROBE_VALUE: &str = "precession.db.ready";

/// DEK 长度
pub(super) const DEK_LEN: usize = 32;

/// 桌面端 Argon2id 内存，单位 KiB（64 MiB）
pub(super) const KDF_M_KIB: u32 = 64 * 1024;

/// 桌面端 Argon2id 迭代次数
pub(super) const KDF_T: u32 = 3;

/// 桌面端 Argon2id 并行度
pub(super) const KDF_P: u32 = 4;

/// 最小密码长度
pub(super) const MIN_PASSWORD_LEN: usize = 6;
