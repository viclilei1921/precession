use serde::Serialize;

/// 数据库状态，给前端展示。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DbStatus {
  /// 库文件或密钥头是否已经存在
  pub(super) exists: bool,
  /// 当前进程里是否有已解开的连接
  pub(super) unlocked: bool,
}
