/// 头文件版本
pub(super) const HEADER_VERSION: u32 = 1;

/// 密钥派生算法
pub(super) const KDF_ALGO: &str = "argon2id";

/// 密钥包装算法
pub(super) const WRAP_ALGO: &str = "xchacha20poly1305";

/// Argon2id 版本
pub(super) const ARGON2_VERSION: u32 = 0x13;

/// KEK 长度
pub(super) const KEK_LEN: usize = 32;

/// 盐长度
pub(super) const SALT_LEN: usize = 16;

/// XChaCha20-Poly1305 nonce 长度
pub(super) const NONCE_LEN: usize = 24;

/// XChaCha20-Poly1305 认证标签长度。密文比 DEK 多这一段。
pub(super) const TAG_LEN: usize = 16;

/// 包装 DEK 时绑上的附加数据。改一个字节，旧头就解不开。
pub(super) const AAD: &[u8] = b"precession.db.dek.v1";

/// Argon2id 允许的最小内存，单位 KiB
pub(super) const MIN_M_KIB: u32 = 8;

/// Argon2id 允许的最大内存，单位 KiB
pub(super) const MAX_M_KIB: u32 = 1024 * 1024;
