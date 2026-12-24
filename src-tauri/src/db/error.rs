use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

use super::crypto::CryptoError;

/// 数据库操作失败。
///
/// 传给前端的是 `{ "code": 1001 }` 这种数字错误码。界面按码和语言取文案。
/// 码从 1001 起按变体顺序固定，已经发出的码不再改。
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
  #[error("密码至少 8 位")]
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
  pub(crate) fn internal(context: &str, err: impl std::fmt::Display) -> Self {
    log::error!("{context}: {err}");
    Self::Internal
  }

  /// 记下底层原因，对外返回无法访问数据目录。
  pub(crate) fn io(context: &str, err: impl std::fmt::Display) -> Self {
    log::error!("{context}: {err}");
    Self::Io
  }

  /// 记下底层原因，对外返回数据库损坏。
  pub(crate) fn corrupt(context: &str, err: impl std::fmt::Display) -> Self {
    log::error!("{context}: {err}");
    Self::Corrupt
  }

  /// 稳定错误码。
  pub const fn code(&self) -> u16 {
    match self {
      Self::WrongPassword => 1001,
      Self::PasswordMismatch => 1002,
      Self::PasswordEmpty => 1003,
      Self::PasswordTooShort => 1004,
      Self::AlreadyExists => 1005,
      Self::NotFound => 1006,
      Self::Corrupt => 1007,
      Self::Locked => 1008,
      Self::Io => 1009,
      Self::Internal => 1010,
      Self::AlreadyUnlocked => 1011,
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

  #[test]
  fn serializes_code() {
    let cases = [
      (DbError::WrongPassword, 1001),
      (DbError::PasswordMismatch, 1002),
      (DbError::PasswordEmpty, 1003),
      (DbError::PasswordTooShort, 1004),
      (DbError::AlreadyExists, 1005),
      (DbError::NotFound, 1006),
      (DbError::Corrupt, 1007),
      (DbError::Locked, 1008),
      (DbError::Io, 1009),
      (DbError::Internal, 1010),
      (DbError::AlreadyUnlocked, 1011),
    ];

    for (err, code) in cases {
      assert_eq!(err.code(), code);
      let value = serde_json::to_value(&err).expect("serialize failed!!");
      assert_eq!(value, serde_json::json!({ "code": code }));
    }
  }
}
