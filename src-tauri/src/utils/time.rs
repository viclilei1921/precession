/// 当前 Unix 毫秒。时钟早于纪元时返回 0。
pub(crate) fn now_unix_ms() -> i64 {
  std::time::SystemTime::now()
    .duration_since(std::time::UNIX_EPOCH)
    .map(|duration| duration.as_millis() as i64)
    .unwrap_or(0)
}

/// 新的 UUID 文本。
pub(crate) fn new_id() -> String {
  uuid::Uuid::new_v4().to_string()
}
