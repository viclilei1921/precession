-- 计划域。列名与云端 plan* 对齐，类型按 SQLite 存放。

CREATE TABLE plan_group (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL,
  color TEXT NOT NULL DEFAULT '',
  system INTEGER NOT NULL DEFAULT 0,
  sort INTEGER NOT NULL DEFAULT 0,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL,
  deleted_at INTEGER
);

CREATE UNIQUE INDEX plan_group_name ON plan_group(name) WHERE deleted_at IS NULL;
CREATE INDEX plan_group_order ON plan_group(sort) WHERE deleted_at IS NULL;

CREATE TABLE plan (
  id TEXT PRIMARY KEY NOT NULL,
  title TEXT NOT NULL,
  body TEXT NOT NULL DEFAULT '',
  status TEXT NOT NULL DEFAULT 'draft',
  priority INTEGER NOT NULL DEFAULT 0,
  scheduled_at INTEGER,
  due_at INTEGER,
  completed_at INTEGER,
  result TEXT NOT NULL DEFAULT '',
  locked INTEGER NOT NULL DEFAULT 0,
  highlight INTEGER NOT NULL DEFAULT 0,
  group_id TEXT REFERENCES plan_group(id) ON DELETE SET NULL,
  parent_id TEXT REFERENCES plan(id) ON DELETE SET NULL,
  all_day INTEGER NOT NULL DEFAULT 0,
  archived INTEGER NOT NULL DEFAULT 0,
  sort INTEGER NOT NULL DEFAULT 0,
  time_zone TEXT NOT NULL DEFAULT '',
  extra TEXT,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL,
  deleted_at INTEGER,
  CHECK (status IN ('draft', 'scheduled', 'done')),
  CHECK (extra IS NULL OR (json_valid(extra) AND json_type(extra) = 'object'))
);

CREATE INDEX plan_scheduled ON plan(scheduled_at) WHERE deleted_at IS NULL;
CREATE INDEX plan_group_sort ON plan(group_id, sort) WHERE deleted_at IS NULL;
CREATE INDEX plan_due ON plan(due_at) WHERE deleted_at IS NULL AND archived = 0 AND status != 'done';
CREATE INDEX plan_parent ON plan(parent_id) WHERE parent_id IS NOT NULL;
CREATE INDEX plan_status_archived ON plan(status, archived) WHERE deleted_at IS NULL;

CREATE TABLE plan_step (
  id TEXT PRIMARY KEY NOT NULL,
  plan_id TEXT NOT NULL REFERENCES plan(id) ON DELETE CASCADE,
  title TEXT NOT NULL,
  done INTEGER NOT NULL DEFAULT 0,
  sort INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX plan_step_plan ON plan_step(plan_id, sort);

CREATE TABLE plan_repeat (
  id TEXT PRIMARY KEY NOT NULL,
  plan_id TEXT NOT NULL UNIQUE REFERENCES plan(id) ON DELETE CASCADE,
  kind TEXT NOT NULL,
  interval INTEGER NOT NULL DEFAULT 1,
  weekdays TEXT NOT NULL DEFAULT '',
  until_at INTEGER,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL,
  CHECK (kind IN ('daily', 'weekly', 'monthly', 'yearly')),
  CHECK (interval >= 1)
);

CREATE TABLE plan_reminder (
  id TEXT PRIMARY KEY NOT NULL,
  plan_id TEXT NOT NULL REFERENCES plan(id) ON DELETE CASCADE,
  remind_at INTEGER NOT NULL,
  note TEXT NOT NULL DEFAULT '',
  triggered INTEGER NOT NULL DEFAULT 0,
  triggered_at INTEGER,
  created_at INTEGER NOT NULL
);

CREATE INDEX plan_reminder_plan ON plan_reminder(plan_id);
CREATE INDEX plan_reminder_due ON plan_reminder(remind_at) WHERE triggered = 0;

CREATE TABLE plan_comment (
  id TEXT PRIMARY KEY NOT NULL,
  plan_id TEXT NOT NULL REFERENCES plan(id) ON DELETE CASCADE,
  body TEXT NOT NULL,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL
);

CREATE INDEX plan_comment_plan ON plan_comment(plan_id);
