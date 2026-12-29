use serde::Serialize;
use serde_json::Value;

/// 一条明文设置。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Setting {
  /// 设置键。
  pub key: String,
  /// JSON 值。
  pub value: Value,
  /// 更新时间，Unix 毫秒。
  pub updated_at: i64,
}
