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

impl CryptoError {
  /// 记下底层原因，对外返回加密操作失败。
  ///
  /// # Errors
  ///
  /// * `Self::Internal` - 加密操作失败
  pub(crate) fn internal(context: &str, err: impl std::fmt::Display) -> Self {
    log::error!("{context}: {err}");
    Self::Internal
  }

  /// 记下底层原因，对外返回密钥材料损坏。
  ///
  /// # Errors
  ///
  /// * `Self::Corrupt` - 密钥材料损坏
  pub(crate) fn corrupt(context: &str, err: impl std::fmt::Display) -> Self {
    log::error!("{context}: {err}");
    Self::Corrupt
  }

  /// 在发生处记下密码不正确。损坏和内部错误已经在转换时写过底层原因。
  pub(crate) fn note(self) -> Self {
    if matches!(self, Self::WrongPassword) {
      log::debug!("{self}");
    }
    self
  }
}
