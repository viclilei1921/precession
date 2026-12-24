-- 全库共用：标签、成员、地点、附件。
-- 计划、手记等业务记录通过 owner + owner_id 挂上这些共用行。
--
-- 约定：
-- - id 为 UUID 文本。
-- - 时间字段为 Unix 毫秒。
-- - 布尔值用 INTEGER 存 0 / 1。
-- - deleted_at 为空表示仍有效；有值表示已软删。

-- 标签。
CREATE TABLE tag (
  id TEXT PRIMARY KEY NOT NULL, -- UUID
  name TEXT NOT NULL, -- 名称。未删除的行里唯一。
  created_at INTEGER NOT NULL, -- 创建时间，Unix 毫秒
  updated_at INTEGER NOT NULL, -- 更新时间，Unix 毫秒
  deleted_at INTEGER -- 软删时间，Unix 毫秒。空表示未删除。
);

-- 未删除标签的名称唯一。
CREATE UNIQUE INDEX tag_name_alive ON tag(name) WHERE deleted_at IS NULL;
-- 按更新时间查找标签。
CREATE INDEX tag_updated_at ON tag(updated_at);

-- 标签挂到某条业务记录上。同一标签可挂到多条记录。
CREATE TABLE tag_ref (
  tag_id TEXT NOT NULL REFERENCES tag(id), -- 标签 id
  owner TEXT NOT NULL, -- 所属记录的种类。计划这边是 plan。
  owner_id TEXT NOT NULL, -- 所属记录的 id
  PRIMARY KEY (tag_id, owner, owner_id)
);

-- 按所属记录查找标签引用。
CREATE INDEX tag_ref_owner ON tag_ref(owner, owner_id);

-- 成员。计划等记录可以关联到人。
CREATE TABLE member (
  id TEXT PRIMARY KEY NOT NULL, -- UUID
  name TEXT NOT NULL, -- 姓名
  relation TEXT NOT NULL DEFAULT '', -- 与用户的关系。空字符串表示未填。
  gender TEXT NOT NULL DEFAULT '', -- 性别。空字符串表示未填。
  birthday INTEGER, -- 生日，Unix 毫秒。空表示未填。
  avatar TEXT NOT NULL DEFAULT '', -- 头像。空字符串表示没有。
  created_at INTEGER NOT NULL, -- 创建时间，Unix 毫秒
  updated_at INTEGER NOT NULL, -- 更新时间，Unix 毫秒
  deleted_at INTEGER -- 软删时间，Unix 毫秒。空表示未删除。
);

-- 按更新时间查找成员。
CREATE INDEX member_updated_at ON member(updated_at);

-- 成员挂到某条业务记录上。同一成员可挂到多条记录。
CREATE TABLE member_ref (
  member_id TEXT NOT NULL REFERENCES member(id), -- 成员 id
  owner TEXT NOT NULL, -- 所属记录的种类。计划这边是 plan。
  owner_id TEXT NOT NULL, -- 所属记录的 id
  PRIMARY KEY (member_id, owner, owner_id)
);

-- 按所属记录查找成员引用。
CREATE INDEX member_ref_owner ON member_ref(owner, owner_id);

-- 地点。
CREATE TABLE place (
  id TEXT PRIMARY KEY NOT NULL, -- UUID
  name TEXT NOT NULL, -- 名称
  created_at INTEGER NOT NULL, -- 创建时间，Unix 毫秒
  updated_at INTEGER NOT NULL, -- 更新时间，Unix 毫秒
  deleted_at INTEGER -- 软删时间，Unix 毫秒。空表示未删除。
);

-- 按更新时间查找地点。
CREATE INDEX place_updated_at ON place(updated_at);

-- 地点挂到某条业务记录上。同一地点可挂到多条记录。
CREATE TABLE place_ref (
  place_id TEXT NOT NULL REFERENCES place(id), -- 地点 id
  owner TEXT NOT NULL, -- 所属记录的种类。计划这边是 plan。
  owner_id TEXT NOT NULL, -- 所属记录的 id
  PRIMARY KEY (place_id, owner, owner_id)
);

-- 按所属记录查找地点引用。
CREATE INDEX place_ref_owner ON place_ref(owner, owner_id);

-- 附件。文件本身落在磁盘上，这里只存元数据。
CREATE TABLE upload (
  id TEXT PRIMARY KEY NOT NULL, -- UUID
  owner TEXT NOT NULL, -- 所属记录的种类。计划这边是 plan。
  owner_id TEXT NOT NULL, -- 所属记录的 id
  kind TEXT NOT NULL, -- 附件种类
  rel_path TEXT NOT NULL DEFAULT '', -- 相对存储路径
  mime TEXT NOT NULL DEFAULT '', -- MIME 类型
  name TEXT NOT NULL DEFAULT '', -- 文件名
  size INTEGER NOT NULL DEFAULT 0, -- 字节大小
  sort INTEGER NOT NULL DEFAULT 0, -- 显示顺序
  locked INTEGER NOT NULL DEFAULT 0, -- 是否锁定，0 / 1
  encrypted INTEGER NOT NULL DEFAULT 0, -- 文件是否加密，0 / 1
  created_at INTEGER NOT NULL -- 创建时间，Unix 毫秒
);

-- 按所属记录查找附件。
CREATE INDEX upload_owner ON upload(owner, owner_id);
