/// 加密层失败原因。
///
/// 数据库层会把它译成用户能读的错误。解密失败记成 `WrongPassword`；头字段、Base64 或长度对不上记成 `Corrupt`；随机源或加密调用失败记成 `Internal`。
#[derive(Debug, thiserror::Error)]
pub enum CryptoError {
  /// 密码不正确
  #[error("密码不正确")]
  WrongPassword,
  /// 密钥材料损坏
  #[error("密钥材料损坏")]
  Corrupt,
  /// 加密操作失败
  #[error("加密操作失败")]
  Internal,
}
