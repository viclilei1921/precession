-- 全库共用：标签、成员、地点、附件。计划通过 owner + owner_id 挂上。

CREATE TABLE tag (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL,
  deleted_at INTEGER
);

CREATE UNIQUE INDEX tag_name_alive ON tag(name) WHERE deleted_at IS NULL;
CREATE INDEX tag_updated_at ON tag(updated_at);

CREATE TABLE tag_ref (
  tag_id TEXT NOT NULL REFERENCES tag(id),
  owner TEXT NOT NULL,
  owner_id TEXT NOT NULL,
  PRIMARY KEY (tag_id, owner, owner_id)
);

CREATE INDEX tag_ref_owner ON tag_ref(owner, owner_id);

CREATE TABLE member (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL,
  relation TEXT NOT NULL DEFAULT '',
  gender TEXT NOT NULL DEFAULT '',
  birthday INTEGER,
  avatar TEXT NOT NULL DEFAULT '',
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL,
  deleted_at INTEGER
);

CREATE INDEX member_updated_at ON member(updated_at);

CREATE TABLE member_ref (
  member_id TEXT NOT NULL REFERENCES member(id),
  owner TEXT NOT NULL,
  owner_id TEXT NOT NULL,
  PRIMARY KEY (member_id, owner, owner_id)
);

CREATE INDEX member_ref_owner ON member_ref(owner, owner_id);

CREATE TABLE place (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL,
  deleted_at INTEGER
);

CREATE INDEX place_updated_at ON place(updated_at);

CREATE TABLE place_ref (
  place_id TEXT NOT NULL REFERENCES place(id),
  owner TEXT NOT NULL,
  owner_id TEXT NOT NULL,
  PRIMARY KEY (place_id, owner, owner_id)
);

CREATE INDEX place_ref_owner ON place_ref(owner, owner_id);

CREATE TABLE upload (
  id TEXT PRIMARY KEY NOT NULL,
  owner TEXT NOT NULL,
  owner_id TEXT NOT NULL,
  kind TEXT NOT NULL,
  rel_path TEXT NOT NULL DEFAULT '',
  mime TEXT NOT NULL DEFAULT '',
  name TEXT NOT NULL DEFAULT '',
  size INTEGER NOT NULL DEFAULT 0,
  sort INTEGER NOT NULL DEFAULT 0,
  locked INTEGER NOT NULL DEFAULT 0,
  encrypted INTEGER NOT NULL DEFAULT 0,
  created_at INTEGER NOT NULL
);

CREATE INDEX upload_owner ON upload(owner, owner_id);
