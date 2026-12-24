use serde::{Deserialize, Serialize};

use super::constants::{ARGON2_VERSION, HEADER_VERSION, KDF_ALGO, MAX_M_KIB, MIN_M_KIB, WRAP_ALGO};
use super::error::CryptoError;

/// 与 `data.sqlite` 成对出现的密钥头。
///
/// 里面是盐、Argon2id 参数，以及被 KEK 包住的 DEK。`validate` 要求版本和算法都与当前实现一致。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct KeyHeader {
  /// 版本号
  pub(super) v: u32,
  /// 密钥派生参数
  pub(super) kdf: KdfHeader,
  /// DEK 包装结果
  pub(super) wrap: WrapHeader,
}

/// Argon2id 参数和盐。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct KdfHeader {
  /// 算法名
  pub(super) algo: String,
  /// Argon2 版本
  pub(super) version: u32,
  /// 内存 KiB
  pub(super) m: u32,
  /// 迭代次数
  pub(super) t: u32,
  /// 并行度
  pub(super) p: u32,
  /// 盐，Base64
  pub(super) salt: String,
}

/// XChaCha20-Poly1305 包装结果。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct WrapHeader {
  /// 算法名
  pub(super) algo: String,
  /// nonce，Base64
  pub(super) nonce: String,
  /// 密文，Base64
  pub(super) ct: String,
}

impl KeyHeader {
  /// 核对版本和算法字段。
  pub(super) fn validate(&self) -> Result<(), CryptoError> {
    if self.v != HEADER_VERSION {
      return Err(CryptoError::corrupt("key header version", "版本不正确"));
    }
    if self.kdf.algo != KDF_ALGO || self.kdf.version != ARGON2_VERSION {
      return Err(CryptoError::corrupt("key header kdf", "算法或版本不正确"));
    }
    if self.wrap.algo != WRAP_ALGO {
      return Err(CryptoError::corrupt("key header wrap", "算法不正确"));
    }
    if !(MIN_M_KIB..=MAX_M_KIB).contains(&self.kdf.m) || self.kdf.t == 0 || self.kdf.p == 0 {
      return Err(CryptoError::corrupt("key header kdf params", "参数不正确"));
    }
    Ok(())
  }

  /// 从 JSON 解析密钥头并校验字段。
  pub(super) fn from_json(raw: &str) -> Result<Self, CryptoError> {
    let header: KeyHeader = serde_json::from_str(raw).map_err(|err| CryptoError::corrupt("key header json", err))?;
    header.validate()?;
    Ok(header)
  }

  /// 格式化成 JSON 字符串。
  pub(super) fn to_json(&self) -> Result<String, CryptoError> {
    serde_json::to_string(self).map_err(|err| CryptoError::internal("key header json write", err))
  }
}
