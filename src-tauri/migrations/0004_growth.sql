-- 成长域。里程碑、瞬间和身高体重沿用本地成长能力，心情、头围、备注和 extra 按手记同样的方式存放。
--
-- 约定：
-- - id 为 UUID 文本。
-- - 时间字段为 Unix 毫秒。
-- - 布尔值用 INTEGER 存 0 / 1。
-- - deleted_at 为空表示仍有效；有值表示已软删。
-- - 成长记录、测量走软删。共用引用在成长记录软删时由业务清掉。
-- - 成员、标签、地点、附件走全库共用表，owner 为 growth。
-- - 主体成员写在本表 member_id；其他一起出现的人走 member_ref。

-- 一条成长记录。里程碑和瞬间共用这一张表。
CREATE TABLE growth (
  id TEXT PRIMARY KEY NOT NULL, -- UUID
  kind TEXT NOT NULL, -- milestone 里程碑 / moment 瞬间
  member_id TEXT NOT NULL REFERENCES member(id), -- 这条记录属于谁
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
  CHECK (kind IN ('milestone', 'moment')),
  CHECK (extra IS NULL OR (json_valid(extra) AND json_type(extra) = 'object'))
);

-- 按成员和时间列出未删除成长记录。
CREATE INDEX growth_member_occurred ON growth(member_id, occurred_at) WHERE deleted_at IS NULL;
-- 按类型和时间列出未删除成长记录。
CREATE INDEX growth_kind_occurred ON growth(kind, occurred_at) WHERE deleted_at IS NULL;
-- 不限成员和类型，按发生时间列出未删除成长记录。
CREATE INDEX growth_occurred ON growth(occurred_at) WHERE deleted_at IS NULL;
-- 高亮成长记录按发生时间列出。
CREATE INDEX growth_highlight ON growth(occurred_at) WHERE deleted_at IS NULL AND highlight = 1;

-- 一次身高体重。同一成员同一天可以记多次。
CREATE TABLE growth_measure (
  id TEXT PRIMARY KEY NOT NULL, -- UUID
  member_id TEXT NOT NULL REFERENCES member(id), -- 这次测量属于谁
  occurred_at INTEGER NOT NULL, -- 测量时间，Unix 毫秒
  height_mm INTEGER NOT NULL, -- 身高，毫米。必须大于 0。
  weight_g INTEGER NOT NULL, -- 体重，克。必须大于 0。
  head_mm INTEGER, -- 头围，毫米。空表示这次没量。有值时必须大于 0。
  note TEXT NOT NULL DEFAULT '', -- 备注。空字符串表示未填。
  extra TEXT, -- 尚未定型的扩展字段。空表示没有扩展；有值时是 JSON 对象。
  created_at INTEGER NOT NULL, -- 创建时间，Unix 毫秒
  updated_at INTEGER NOT NULL, -- 更新时间，Unix 毫秒
  deleted_at INTEGER, -- 软删时间，Unix 毫秒。空表示未删除。
  CHECK (height_mm > 0),
  CHECK (weight_g > 0),
  CHECK (head_mm IS NULL OR head_mm > 0),
  CHECK (extra IS NULL OR (json_valid(extra) AND json_type(extra) = 'object'))
);

-- 按成员和时间列出未删除测量。
CREATE INDEX growth_measure_member ON growth_measure(member_id, occurred_at) WHERE deleted_at IS NULL;
