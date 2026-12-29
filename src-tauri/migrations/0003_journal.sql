-- 手记域。类型、流转沿用本地手记能力，心情和 extra 按计划域同样的方式存放。
--
-- 约定：
-- - id 为 UUID 文本。
-- - 时间字段为 Unix 毫秒。
-- - 布尔值用 INTEGER 存 0 / 1。
-- - deleted_at 为空表示仍有效；有值表示已软删。
-- - 手记走软删。流转在手记软删时由业务清掉；
--   外键上的 CASCADE 只在硬删时生效。
-- - 成员、标签、地点、附件走全库共用表，owner 为 journal。

-- 一条手记。日记、灵感、写作共用这一张表。
CREATE TABLE journal (
  id TEXT PRIMARY KEY NOT NULL, -- UUID
  kind TEXT NOT NULL, -- diary 日记 / spark 灵感 / writing 写作
  occurred_at INTEGER NOT NULL, -- 发生时间，Unix 毫秒
  title TEXT NOT NULL, -- 标题
  body TEXT NOT NULL DEFAULT '', -- 正文。locked 为 1 时存封存后的密文。
  mood TEXT NOT NULL DEFAULT '', -- 心情。空字符串表示未填。
  locked INTEGER NOT NULL DEFAULT 0, -- 是否锁定，0 / 1
  highlight INTEGER NOT NULL DEFAULT 0, -- 是否高亮，0 / 1
  extra TEXT, -- 尚未定型的扩展字段。空表示没有扩展；有值时是 JSON 对象。
  created_at INTEGER NOT NULL, -- 创建时间，Unix 毫秒
  updated_at INTEGER NOT NULL, -- 更新时间，Unix 毫秒
  deleted_at INTEGER, -- 软删时间，Unix 毫秒。空表示未删除。
  CHECK (kind IN ('diary', 'spark', 'writing')),
  CHECK (extra IS NULL OR (json_valid(extra) AND json_type(extra) = 'object'))
);

-- 按类型和时间列出未删除手记。
CREATE INDEX journal_kind_occurred ON journal(kind, occurred_at) WHERE deleted_at IS NULL;
-- 不限类型，按发生时间列出未删除手记。
CREATE INDEX journal_occurred ON journal(occurred_at) WHERE deleted_at IS NULL;
-- 高亮手记按发生时间列出。
CREATE INDEX journal_highlight ON journal(occurred_at) WHERE deleted_at IS NULL AND highlight = 1;

-- 手记之间的流转。灵感到写作，写作到日记。
CREATE TABLE journal_link (
  id TEXT PRIMARY KEY NOT NULL, -- UUID
  from_id TEXT NOT NULL REFERENCES journal(id) ON DELETE CASCADE, -- 来源手记
  to_id TEXT NOT NULL REFERENCES journal(id) ON DELETE CASCADE, -- 目标手记
  kind TEXT NOT NULL, -- spark_to_writing 灵感到写作 / writing_to_diary 写作到日记
  created_at INTEGER NOT NULL, -- 创建时间，Unix 毫秒
  CHECK (kind IN ('spark_to_writing', 'writing_to_diary')),
  CHECK (from_id != to_id)
);

-- 同一对端点、同一种流转只保留一条。
CREATE UNIQUE INDEX journal_link_pair ON journal_link(from_id, to_id, kind);
-- 按来源手记查找流转。
CREATE INDEX journal_link_from ON journal_link(from_id);
-- 按目标手记查找流转。
CREATE INDEX journal_link_to ON journal_link(to_id);
