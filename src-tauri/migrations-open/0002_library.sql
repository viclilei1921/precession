-- 日常书库。启动即可读写，不走档案密码。
-- 书目字段吸收云端 reading_items，进度和书摘沿用本地书库能力。
--
-- 约定：
-- - id 为 UUID 文本。
-- - 时间字段为 Unix 毫秒。
-- - 布尔值用 INTEGER 存 0 / 1。
-- - deleted_at 为空表示仍有效；有值表示已软删。
-- - 书籍、书摘走软删。附件在书籍软删时由业务清掉。
-- - 封面走附件，owner 为 book，kind 为 cover。

-- 书架上的一本书。
CREATE TABLE book (
  id TEXT PRIMARY KEY NOT NULL, -- UUID
  title TEXT NOT NULL, -- 书名
  subtitle TEXT NOT NULL DEFAULT '', -- 副标题。空字符串表示未填。
  author TEXT NOT NULL DEFAULT '', -- 作者。空字符串表示未填。
  publisher TEXT NOT NULL DEFAULT '', -- 出版社。空字符串表示未填。
  isbn TEXT NOT NULL DEFAULT '', -- ISBN。空字符串表示未填。
  status TEXT NOT NULL DEFAULT 'want', -- want 想读 / reading 在读 / finished 读完 / dropped 放下
  progress REAL NOT NULL DEFAULT 0, -- 阅读进度，0 到 1
  current_page INTEGER, -- 当前页。空表示还没有页码进度。
  total_pages INTEGER, -- 总页数。空表示未知。
  rating INTEGER, -- 评分。空表示未评。有值时为 1 到 5。
  started_at INTEGER, -- 开始阅读时间，Unix 毫秒
  finished_at INTEGER, -- 读完时间，Unix 毫秒
  sort INTEGER NOT NULL DEFAULT 0, -- 书架内排序
  extra TEXT, -- 尚未定型的扩展字段。空表示没有扩展；有值时是 JSON 对象。
  created_at INTEGER NOT NULL, -- 创建时间，Unix 毫秒
  updated_at INTEGER NOT NULL, -- 更新时间，Unix 毫秒
  deleted_at INTEGER, -- 软删时间，Unix 毫秒。空表示未删除。
  CHECK (status IN ('want', 'reading', 'finished', 'dropped')),
  CHECK (progress >= 0 AND progress <= 1),
  CHECK (current_page IS NULL OR current_page >= 0),
  CHECK (total_pages IS NULL OR total_pages >= 0),
  CHECK (rating IS NULL OR (rating >= 1 AND rating <= 5)),
  CHECK (extra IS NULL OR (json_valid(extra) AND json_type(extra) = 'object'))
);

-- 按状态和更新时间列出未删除书籍。
CREATE INDEX book_status_updated ON book(status, updated_at) WHERE deleted_at IS NULL;
-- 不限状态，按更新时间列出未删除书籍。
CREATE INDEX book_updated ON book(updated_at) WHERE deleted_at IS NULL;
-- 未删除书籍按排序列出。
CREATE INDEX book_sort ON book(sort, created_at) WHERE deleted_at IS NULL;

-- 书摘或读书笔记。一条笔记属于一本书。
CREATE TABLE book_note (
  id TEXT PRIMARY KEY NOT NULL, -- UUID
  book_id TEXT NOT NULL REFERENCES book(id), -- 所属书籍
  kind TEXT NOT NULL, -- excerpt 书摘 / note 笔记
  occurred_at INTEGER NOT NULL, -- 发生时间，Unix 毫秒
  title TEXT NOT NULL DEFAULT '', -- 标题。空字符串表示未填。
  body TEXT NOT NULL DEFAULT '', -- 正文
  chapter TEXT NOT NULL DEFAULT '', -- 章节。空字符串表示未填。
  location TEXT NOT NULL DEFAULT '', -- 书内位置，例如 CFI 或页码。空字符串表示未填。
  highlight INTEGER NOT NULL DEFAULT 0, -- 是否高亮，0 / 1
  extra TEXT, -- 尚未定型的扩展字段。空表示没有扩展；有值时是 JSON 对象。
  created_at INTEGER NOT NULL, -- 创建时间，Unix 毫秒
  updated_at INTEGER NOT NULL, -- 更新时间，Unix 毫秒
  deleted_at INTEGER, -- 软删时间，Unix 毫秒。空表示未删除。
  CHECK (kind IN ('excerpt', 'note')),
  CHECK (extra IS NULL OR (json_valid(extra) AND json_type(extra) = 'object'))
);

-- 按书籍和发生时间列出未删除书摘。
CREATE INDEX book_note_book ON book_note(book_id, occurred_at) WHERE deleted_at IS NULL;
-- 不限书籍，按发生时间列出未删除书摘。
CREATE INDEX book_note_occurred ON book_note(occurred_at) WHERE deleted_at IS NULL;

-- 日常书库附件。文件落在 data/db/library/，这里只存元数据。
CREATE TABLE upload (
  id TEXT PRIMARY KEY NOT NULL, -- UUID
  owner TEXT NOT NULL, -- book / book_note
  owner_id TEXT NOT NULL, -- 所属记录的 id
  kind TEXT NOT NULL, -- book 正文 / cover 封面 / image 图片 / file 其他文件
  rel_path TEXT NOT NULL DEFAULT '', -- 相对 data/db/ 的路径
  mime TEXT NOT NULL DEFAULT '', -- MIME 类型
  name TEXT NOT NULL DEFAULT '', -- 文件名
  size INTEGER NOT NULL DEFAULT 0, -- 字节大小
  sort INTEGER NOT NULL DEFAULT 0, -- 显示顺序
  created_at INTEGER NOT NULL -- 创建时间，Unix 毫秒
);

-- 按所属记录查找附件。
CREATE INDEX upload_owner ON upload(owner, owner_id);
