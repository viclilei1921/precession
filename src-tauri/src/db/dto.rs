use serde::Serialize;

/// 数据库状态
///
/// 用于前端展示数据库状态。
///
/// # 字段
/// - `exists`: 数据库文件是否存在
/// - `unlocked`: 数据库是否已解锁
///
/// # 示例
/// ```
/// let status = DbStatus { exists: true, unlocked: false };
/// assert!(status.exists && !status.unlocked);
/// ```
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DbStatus {
  /// 数据库文件是否存在
  pub exists: bool,
  /// 数据库是否已解锁
  pub unlocked: bool,
}
