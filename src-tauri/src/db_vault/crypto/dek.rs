use argon2::{Algorithm, Argon2, Params, Version};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use rand::TryRng;
use rand::rngs::SysRng;
use zeroize::{Zeroize, Zeroizing};

use super::super::constants::DEK_LEN;
use super::constants::{
  AAD, ARGON2_VERSION, HEADER_VERSION, KDF_ALGO, KEK_LEN, NONCE_LEN, SALT_LEN, TAG_LEN, WRAP_ALGO,
};
use super::dto::{KdfHeader, KeyHeader, WrapHeader};
use super::error::CryptoError;

/// 用密码生成 DEK，并返回要写入 `key.header.json` 的字符串。
///
/// 建库时 SQLCipher 立刻要用这份 DEK，所以和头文件一起返回，不必再用同一密码解一次。
///
/// 主要步骤:
///
/// 1. 生成随机 DEK, 丢弃时清零。
/// 2. 生成随机盐, 丢弃时清零。
/// 3. 派生KEK, 丢弃时清零。
/// 4. 包装DEK, 丢弃时清零。
/// 5. 编码盐、nonce和密文
/// 6. 生成头文件
/// 7. 返回DEK和头文件
///
/// # Arguments
///
/// * `password` - 密码
/// * `m_kib` - 内存 KiB
/// * `t` - 迭代次数
/// * `p` - 并行度
///
/// # Returns
///
/// * `Zeroizing<[u8; DEK_LEN]>` - DEK
/// * `String` - `key.header.json` 的内容
///
/// # Errors
///
/// * `CryptoError` - 错误
pub fn create_dek(
  password: &str,
  m_kib: u32,
  t: u32,
  p: u32,
) -> Result<(Zeroizing<[u8; DEK_LEN]>, String), CryptoError> {
  // 生成随机 DEK, 丢弃时清零。(这里的DEK用来加密数据库文件)
  let mut dek = Zeroizing::new([0u8; DEK_LEN]);
  SysRng.try_fill_bytes(dek.as_mut()).map_err(|err| CryptoError::internal("create dek rng", err))?;

  // 生成随机盐, 丢弃时清零。(这里的盐用来派生KEK)
  let mut salt = Zeroizing::new([0u8; SALT_LEN]);
  SysRng.try_fill_bytes(salt.as_mut()).map_err(|err| CryptoError::internal("create salt rng", err))?;

  // 派生KEK, 丢弃时清零。(这里的KEK用来包装和解包DEK)
  let params = Params::new(m_kib, t, p, Some(KEK_LEN)).map_err(|err| CryptoError::corrupt("create dek params", err))?;
  let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
  let mut kek = Zeroizing::new([0u8; KEK_LEN]);
  argon2
    .hash_password_into(password.as_bytes(), salt.as_ref(), kek.as_mut())
    .map_err(|err| CryptoError::internal("create dek kdf", err))?;

  // 包装DEK, 丢弃时清零。(这里的nonce和ct用来解包DEK)
  let cipher = XChaCha20Poly1305::new(&Key::from(*kek));
  let mut nonce_bytes = [0u8; NONCE_LEN];
  SysRng.try_fill_bytes(&mut nonce_bytes).map_err(|err| CryptoError::internal("create dek nonce rng", err))?;
  let nonce = XNonce::from(nonce_bytes);
  let ct = cipher
    .encrypt(&nonce, Payload { msg: dek.as_ref(), aad: AAD })
    .map_err(|err| CryptoError::internal("create dek wrap", err))?;

  // 编码盐、nonce和密文
  let salt = BASE64.encode(salt.as_ref());
  let nonce = BASE64.encode(nonce);
  let ct = BASE64.encode(ct);

  // 生成头文件
  let header = KeyHeader {
    v: HEADER_VERSION,
    kdf: KdfHeader { algo: KDF_ALGO.to_string(), version: ARGON2_VERSION, m: m_kib, t: t, p: p, salt },
    wrap: WrapHeader { algo: WRAP_ALGO.to_string(), nonce, ct },
  };
  header.validate()?;

  // 返回DEK和头文件
  Ok((dek, header.to_json()?))
}

/// 用密码和 `key.header.json` 的内容解密 DEK。密码错或头损坏时返回错误，不返回部分明文。
///
/// 主要步骤:
///
/// 1. 解析头文件
/// 2. 检查头文件是否正确
/// 3. 解码盐、nonce和密文
/// 4. 检查盐、nonce和密文长度是否正确
/// 5. 派生KEK
/// 6. 解包DEK
/// 7. 返回DEK
///
/// # Arguments
///
/// * `password` - 密码
/// * `header_json` - `key.header.json` 的内容
///
/// # Returns
///
/// * `Zeroizing<[u8; DEK_LEN]>` - DEK
///
/// # Errors
///
/// * `CryptoError` - 错误
pub fn decrypt_dek(password: &str, header_json: &str) -> Result<Zeroizing<[u8; DEK_LEN]>, CryptoError> {
  let header = KeyHeader::from_json(header_json)?;
  header.validate()?;

  // 解码盐、nonce和密文
  let salt = BASE64.decode(&header.kdf.salt.trim()).map_err(|err| CryptoError::corrupt("decode salt", err))?;
  let nonce = BASE64.decode(&header.wrap.nonce.trim()).map_err(|err| CryptoError::corrupt("decode nonce", err))?;
  let ct = BASE64.decode(&header.wrap.ct.trim()).map_err(|err| CryptoError::corrupt("decode wrap", err))?;

  // 检查盐、nonce和密文长度是否正确
  if salt.len() != SALT_LEN {
    return Err(CryptoError::corrupt("salt length", "长度不正确"));
  }
  if nonce.len() != NONCE_LEN {
    return Err(CryptoError::corrupt("nonce length", "长度不正确"));
  }
  if ct.len() != DEK_LEN + TAG_LEN {
    return Err(CryptoError::corrupt("wrap length", "长度不正确"));
  }

  // 派生KEK
  let params = Params::new(header.kdf.m, header.kdf.t, header.kdf.p, Some(KEK_LEN))
    .map_err(|err| CryptoError::corrupt("decrypt dek params", err))?;
  let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
  let mut kek = Zeroizing::new([0u8; KEK_LEN]);
  argon2
    .hash_password_into(password.as_bytes(), salt.as_ref(), kek.as_mut())
    .map_err(|err| CryptoError::internal("decrypt dek kdf", err))?;

  // 解包DEK
  let cipher = XChaCha20Poly1305::new(&Key::from(*kek));
  let nonce = XNonce::try_from(nonce.as_ref()).map_err(|err| CryptoError::corrupt("nonce bytes", err))?;
  let mut plain =
    cipher.decrypt(&nonce, Payload { msg: &ct, aad: AAD }).map_err(|_| CryptoError::WrongPassword.note())?;
  let dek: [u8; DEK_LEN] = plain.as_slice().try_into().map_err(|_| CryptoError::corrupt("dek length", "长度不正确"))?;
  plain.zeroize();

  Ok(Zeroizing::new(dek))
}

#[cfg(test)]
mod tests {
  use super::*;

  // 密码 "correct horse"。
  // create_dek 得到 DEK 和密钥头，再用同一密码 decrypt_dek。
  // 解开的字节必须与原始 DEK 逐字节相同。
  // 内存至少要 8 * p KiB，否则 Argon2 直接拒绝。
  #[test]
  fn seal_open_dek_roundtrip() {
    let (dek, header) = create_dek("correct horse", 32, 3, 4).unwrap();
    let opened = decrypt_dek("correct horse", &header).unwrap();
    assert_eq!(dek.as_ref(), opened.as_ref());
  }

  // 密码 "correct horse"。
  // create_dek 得到密钥头，再用错误的密码 decrypt_dek。
  // 应该返回 WrongPassword 错误。
  #[test]
  fn wrong_password() {
    let (_dek, header) = create_dek("correct horse", 32, 3, 4).unwrap();
    let err = decrypt_dek("wrong password", &header).unwrap_err();
    assert!(matches!(err, CryptoError::WrongPassword));
  }
}
