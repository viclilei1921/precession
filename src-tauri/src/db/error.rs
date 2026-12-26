use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

use super::crypto::CryptoError;
use crate::utils::{INTERNAL, LOCKED};

/// 数据库操作失败。
///
/// 传给前端的是 `{ "code": 1101 }` 这种数字错误码。界面按码和语言取文案。
/// 模块号 `11`。未解锁和内部失败走公共码 `1001` / `1002`。已经发出的码不再改。
/// `Display` 里的中文只给日志和调试看。
#[derive(Debug, thiserror::Error)]
pub enum DbError {
  /// 密码不正确
  #[error("密码不正确")]
  WrongPassword,
  /// 两次输入的密码不一致
  #[error("两次输入的密码不一致")]
  PasswordMismatch,
  /// 密码不能为空
  #[error("密码不能为空")]
  PasswordEmpty,
  /// 密码太短
  #[error("密码至少 6 位")]
  PasswordTooShort,
  /// 数据库已存在
  #[error("数据库已存在")]
  AlreadyExists,
  /// 数据库不存在
  #[error("数据库不存在")]
  NotFound,
  /// 数据库损坏
  #[error("数据库损坏")]
  Corrupt,
  /// 数据库未解锁
  #[error("数据库未解锁")]
  Locked,
  /// 无法访问数据目录
  #[error("无法访问数据目录")]
  Io,
  /// 操作失败
  #[error("操作失败")]
  Internal,
  /// 数据库已解锁
  #[error("数据库已解锁")]
  AlreadyUnlocked,
}

impl DbError {
  /// 记下底层原因，对外返回内部错误。
  ///
  /// # Errors
  ///
  /// * `Self::Internal` - 内部错误
  pub(crate) fn internal(context: &str, err: impl std::fmt::Display) -> Self {
    log::error!("{context}: {err}");
    Self::Internal
  }

  /// 记下底层原因，对外返回无法访问数据目录。
  ///
  /// # Errors
  ///
  /// * `Self::Io` - 无法访问数据目录
  pub(crate) fn io(context: &str, err: impl std::fmt::Display) -> Self {
    log::error!("{context}: {err}");
    Self::Io
  }

  /// 记下底层原因，对外返回数据库损坏。
  ///
  /// # Errors
  ///
  /// * `Self::Corrupt` - 数据库损坏
  pub(crate) fn corrupt(context: &str, err: impl std::fmt::Display) -> Self {
    log::error!("{context}: {err}");
    Self::Corrupt
  }

  /// 在发生处记下用户可见失败。
  ///
  /// IO、损坏和内部错误已经在转换时写过底层原因，这里不再重复。
  pub(crate) fn note(self) -> Self {
    if !matches!(self, Self::Io | Self::Corrupt | Self::Internal) {
      log::debug!("{self}");
    }
    self
  }

  /// 稳定错误码。
  pub const fn code(&self) -> u16 {
    match self {
      Self::PasswordEmpty => 1101,
      Self::PasswordTooShort => 1102,
      Self::PasswordMismatch => 1103,
      Self::WrongPassword => 1104,
      Self::AlreadyExists => 1120,
      Self::AlreadyUnlocked => 1121,
      Self::NotFound => 1130,
      Self::Corrupt => 1140,
      Self::Io => 1141,
      Self::Locked => LOCKED,
      Self::Internal => INTERNAL,
    }
  }
}

impl From<CryptoError> for DbError {
  fn from(err: CryptoError) -> Self {
    match err {
      CryptoError::WrongPassword => DbError::WrongPassword,
      CryptoError::Corrupt => DbError::Corrupt,
      CryptoError::Internal => DbError::Internal,
    }
  }
}

/// 枚举标签在 JSON 里只能是字符串，所以这里手写序列化，让 `code` 成为数字。
impl Serialize for DbError {
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    let mut state = serializer.serialize_struct("DbError", 1)?;
    state.serialize_field("code", &self.code())?;
    state.end()
  }
}

#[cfg(test)]
mod tests {
  use super::DbError;
  use crate::utils::{INTERNAL, LOCKED};

  #[test]
  fn serializes_code() {
    let cases = [
      (DbError::PasswordEmpty, 1101),
      (DbError::PasswordTooShort, 1102),
      (DbError::PasswordMismatch, 1103),
      (DbError::WrongPassword, 1104),
      (DbError::AlreadyExists, 1120),
      (DbError::AlreadyUnlocked, 1121),
      (DbError::NotFound, 1130),
      (DbError::Corrupt, 1140),
      (DbError::Io, 1141),
      (DbError::Locked, LOCKED),
      (DbError::Internal, INTERNAL),
    ];

    for (err, code) in cases {
      assert_eq!(err.code(), code);
      let value = serde_json::to_value(&err).expect("serialize failed!!");
      assert_eq!(value, serde_json::json!({ "code": code }));
    }
  }
}
