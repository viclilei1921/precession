use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

/// 读取本机信息失败。
///
/// 传给前端的是 `{ "code": 1201 }`。界面按码和语言取文案。
/// 模块号 `12`。已经发出的码不再改。
/// `Display` 里的中文只给日志和调试看。
#[derive(Debug, thiserror::Error)]
pub enum SysError {
  /// 无法读取本机信息
  #[error("无法读取本机信息")]
  Read,
}

impl SysError {
  /// 记下底层原因，对外返回无法读取本机信息。
  ///
  /// # Arguments
  ///
  /// * `context` - 上下文
  /// * `err` - 错误
  ///
  /// # Errors
  ///
  /// 返回 `SysError::Read`。
  pub(crate) fn read(context: &str, err: impl std::fmt::Display) -> Self {
    log::error!("{context}: {err}");
    Self::Read
  }

  /// 稳定错误码。
  pub const fn code(&self) -> u16 {
    match self {
      Self::Read => 1201,
    }
  }
}

/// 枚举标签在 JSON 里只能是字符串，所以这里手写序列化，让 `code` 成为数字。
impl Serialize for SysError {
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    let mut state = serializer.serialize_struct("SysError", 1)?;
    state.serialize_field("code", &self.code())?;
    state.end()
  }
}

#[cfg(test)]
mod tests {
  use super::SysError;

  #[test]
  fn serializes_code() {
    let err = SysError::Read;
    assert_eq!(err.code(), 1201);
    let value = serde_json::to_value(&err).expect("serialize failed!!");
    assert_eq!(value, serde_json::json!({ "code": 1201 }));
  }
}
