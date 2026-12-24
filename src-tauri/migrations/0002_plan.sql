-- 计划域。列名与云端 plan* 对齐，类型按 SQLite 存放。
--
-- 约定：
-- - id 为 UUID 文本。
-- - 时间字段为 Unix 毫秒。
-- - 布尔值用 INTEGER 存 0 / 1。
-- - deleted_at 为空表示仍有效；有值表示已软删。
-- - 计划、清单走软删。步骤、重复、提醒、评论在计划软删时由业务清掉；
--   外键上的 CASCADE / SET NULL 只在硬删时生效。

-- 计划清单。
CREATE TABLE plan_group (
  id TEXT PRIMARY KEY NOT NULL, -- UUID
  name TEXT NOT NULL, -- 名称。未删除的行里唯一。
  color TEXT NOT NULL DEFAULT '', -- 颜色。空字符串表示未设。
  system INTEGER NOT NULL DEFAULT 0, -- 系统清单，0 / 1。为 1 时不能删除。
  sort INTEGER NOT NULL DEFAULT 0, -- 清单之间的排序
  created_at INTEGER NOT NULL, -- 创建时间，Unix 毫秒
  updated_at INTEGER NOT NULL, -- 更新时间，Unix 毫秒
  deleted_at INTEGER -- 软删时间，Unix 毫秒。空表示未删除。
);

-- 未删除清单的名称唯一。
CREATE UNIQUE INDEX plan_group_name ON plan_group(name) WHERE deleted_at IS NULL;
-- 未删除清单按排序列出。
CREATE INDEX plan_group_order ON plan_group(sort) WHERE deleted_at IS NULL;

-- 一条计划。
CREATE TABLE plan (
  id TEXT PRIMARY KEY NOT NULL, -- UUID
  title TEXT NOT NULL, -- 标题
  body TEXT NOT NULL DEFAULT '', -- 正文
  status TEXT NOT NULL DEFAULT 'draft', -- draft 草稿 / scheduled 已安排 / done 已完成
  priority INTEGER NOT NULL DEFAULT 0, -- 优先级，默认 0
  scheduled_at INTEGER, -- 安排时间，Unix 毫秒。空表示还没排期。
  due_at INTEGER, -- 截止时间，Unix 毫秒。空表示没有截止。
  completed_at INTEGER, -- 完成时间，Unix 毫秒。未完成时为空。
  result TEXT NOT NULL DEFAULT '', -- 完成时写下的结果
  locked INTEGER NOT NULL DEFAULT 0, -- 是否锁定，0 / 1
  highlight INTEGER NOT NULL DEFAULT 0, -- 是否高亮，0 / 1
  group_id TEXT REFERENCES plan_group(id) ON DELETE SET NULL, -- 所属清单。空表示不在任何清单里。
  parent_id TEXT REFERENCES plan(id) ON DELETE SET NULL, -- 父计划。空表示这是顶层计划。
  all_day INTEGER NOT NULL DEFAULT 0, -- 是否全天，0 / 1
  archived INTEGER NOT NULL DEFAULT 0, -- 是否已归档，0 / 1。和软删分开。
  sort INTEGER NOT NULL DEFAULT 0, -- 同一清单内的排序
  time_zone TEXT NOT NULL DEFAULT '', -- 时区。空字符串表示未设。
  extra TEXT, -- 尚未定型的扩展字段。空表示没有扩展；有值时是 JSON 对象。
  created_at INTEGER NOT NULL, -- 创建时间，Unix 毫秒
  updated_at INTEGER NOT NULL, -- 更新时间，Unix 毫秒
  deleted_at INTEGER, -- 软删时间，Unix 毫秒。空表示未删除。
  CHECK (status IN ('draft', 'scheduled', 'done')),
  CHECK (extra IS NULL OR (json_valid(extra) AND json_type(extra) = 'object'))
);

-- 按安排时间查未删除计划。
CREATE INDEX plan_scheduled ON plan(scheduled_at) WHERE deleted_at IS NULL;
-- 清单内排序。
CREATE INDEX plan_group_sort ON plan(group_id, sort) WHERE deleted_at IS NULL;
-- 未完成且未归档的截止时间。
CREATE INDEX plan_due ON plan(due_at) WHERE deleted_at IS NULL AND archived = 0 AND status != 'done';
-- 按父计划找子计划。
CREATE INDEX plan_parent ON plan(parent_id) WHERE parent_id IS NOT NULL;
-- 按状态和归档筛选。
CREATE INDEX plan_status_archived ON plan(status, archived) WHERE deleted_at IS NULL;

-- 计划里的一步。保存时整份替换，顺序按 sort。
CREATE TABLE plan_step (
  id TEXT PRIMARY KEY NOT NULL, -- UUID
  plan_id TEXT NOT NULL REFERENCES plan(id) ON DELETE CASCADE, -- 所属计划
  title TEXT NOT NULL, -- 步骤标题
  done INTEGER NOT NULL DEFAULT 0, -- 是否已完成，0 / 1
  sort INTEGER NOT NULL DEFAULT 0 -- 在该计划步骤中的顺序，从 0 起
);

-- 按计划取出步骤并按顺序排列。
CREATE INDEX plan_step_plan ON plan_step(plan_id, sort);

-- 重复规则。一条计划最多一条。只存规则，不生成实例。
CREATE TABLE plan_repeat (
  id TEXT PRIMARY KEY NOT NULL, -- UUID
  plan_id TEXT NOT NULL UNIQUE REFERENCES plan(id) ON DELETE CASCADE, -- 所属计划
  kind TEXT NOT NULL, -- daily 每天 / weekly 每周 / monthly 每月 / yearly 每年
  interval INTEGER NOT NULL DEFAULT 1, -- 每隔多少个周期重复一次，至少为 1
  weekdays TEXT NOT NULL DEFAULT '', -- 每周重复时的星期，逗号分隔，例如 1,3
  until_at INTEGER, -- 重复截止时间，Unix 毫秒。空表示不截止。
  created_at INTEGER NOT NULL, -- 创建时间，Unix 毫秒
  updated_at INTEGER NOT NULL, -- 更新时间，Unix 毫秒
  CHECK (kind IN ('daily', 'weekly', 'monthly', 'yearly')),
  CHECK (interval >= 1)
);

-- 一条提醒。本期只落库，不发系统通知。
CREATE TABLE plan_reminder (
  id TEXT PRIMARY KEY NOT NULL, -- UUID
  plan_id TEXT NOT NULL REFERENCES plan(id) ON DELETE CASCADE, -- 所属计划
  remind_at INTEGER NOT NULL, -- 提醒时间，Unix 毫秒
  note TEXT NOT NULL DEFAULT '', -- 提醒备注
  triggered INTEGER NOT NULL DEFAULT 0, -- 是否已经触发，0 / 1
  triggered_at INTEGER, -- 触发时间，Unix 毫秒。未触发时为空。
  created_at INTEGER NOT NULL -- 创建时间，Unix 毫秒
);

-- 按计划取出提醒。
CREATE INDEX plan_reminder_plan ON plan_reminder(plan_id);
-- 尚未触发的提醒，按时间取出。
CREATE INDEX plan_reminder_due ON plan_reminder(remind_at) WHERE triggered = 0;

-- 计划上的一条评论。
CREATE TABLE plan_comment (
  id TEXT PRIMARY KEY NOT NULL, -- UUID
  plan_id TEXT NOT NULL REFERENCES plan(id) ON DELETE CASCADE, -- 所属计划
  body TEXT NOT NULL, -- 评论正文
  created_at INTEGER NOT NULL, -- 创建时间，Unix 毫秒
  updated_at INTEGER NOT NULL -- 更新时间，Unix 毫秒
);

-- 按计划取出评论。
CREATE INDEX plan_comment_plan ON plan_comment(plan_id);
