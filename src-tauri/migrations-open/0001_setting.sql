-- 明文设置。启动即可读写。语言、主题也存在这里。
--
-- 约定：
-- - key 为设置键。
-- - value 为 JSON 文本。
-- - 时间字段为 Unix 毫秒。

-- 一条设置。
CREATE TABLE setting (
  key TEXT PRIMARY KEY NOT NULL, -- 设置键
  value TEXT NOT NULL, -- JSON 文本
  updated_at INTEGER NOT NULL -- 更新时间，Unix 毫秒
);
