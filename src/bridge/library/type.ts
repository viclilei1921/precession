/**
 * 阅读状态。
 *
 * - `want`: 想读
 * - `reading`: 在读
 * - `finished`: 读完
 * - `dropped`: 放下
 */
export type BookStatus = 'want' | 'reading' | 'finished' | 'dropped';

/**
 * 书摘或笔记类型。
 *
 * - `excerpt`: 书摘
 * - `note`: 笔记
 */
export type BookNoteKind = 'excerpt' | 'note';

/** 挂在书籍或书摘上的附件。 */
export type BookUpload = {
  /** 附件 id。 */
  id: string;
  /** 附件种类。 */
  kind: string;
  /** 文件名。 */
  name: string;
  /** MIME 类型。 */
  mime: string;
  /** 字节大小。 */
  size: number;
  /** 显示顺序。 */
  sort: number;
};

/** 书架上的一本书。时间都是 Unix 毫秒。 */
export type Book = {
  /** 书籍 id。 */
  id: string;
  /** 书名。 */
  title: string;
  /** 副标题。空字符串表示未填。 */
  subtitle: string;
  /** 作者。空字符串表示未填。 */
  author: string;
  /** 出版社。空字符串表示未填。 */
  publisher: string;
  /** ISBN。空字符串表示未填。 */
  isbn: string;
  /** 阅读状态。 */
  status: BookStatus;
  /** 阅读进度，0 到 1。 */
  progress: number;
  /** 当前页。空表示还没有页码进度。 */
  currentPage: number | null;
  /** 总页数。空表示未知。 */
  totalPages: number | null;
  /** 评分。空表示未评。 */
  rating: number | null;
  /** 开始阅读时间，Unix 毫秒。 */
  startedAt: number | null;
  /** 读完时间，Unix 毫秒。 */
  finishedAt: number | null;
  /** 书架内排序。 */
  sort: number;
  /** 尚未定型的扩展字段。空表示没有扩展；有值时是 JSON 对象。 */
  extra: Record<string, unknown> | null;
  /** 附件。 */
  uploads: BookUpload[];
  /** 创建时间，Unix 毫秒。 */
  createdAt: number;
  /** 更新时间，Unix 毫秒。 */
  updatedAt: number;
};

/** 列出书籍的条件。 */
export type BookQuery = {
  /** 只列出该状态。省略时不限状态。 */
  status?: BookStatus;
};

/** 新建书籍。省略的字段用默认值。 */
export type BookInput = {
  /** 书名。去掉首尾空白后不能为空。 */
  title: string;
  /** 副标题。 */
  subtitle?: string;
  /** 作者。 */
  author?: string;
  /** 出版社。 */
  publisher?: string;
  /** ISBN。 */
  isbn?: string;
  /** 阅读状态。省略时为 `want`。 */
  status?: BookStatus;
  /** 阅读进度，0 到 1。省略时为 0。 */
  progress?: number;
  /** 当前页。 */
  currentPage?: number | null;
  /** 总页数。 */
  totalPages?: number | null;
  /** 评分。 */
  rating?: number | null;
  /** 开始阅读时间，Unix 毫秒。 */
  startedAt?: number | null;
  /** 读完时间，Unix 毫秒。 */
  finishedAt?: number | null;
  /** 书架内排序。 */
  sort?: number;
  /** 扩展字段。有值时必须是 JSON 对象。 */
  extra?: Record<string, unknown> | null;
};

/**
 * 更新书籍。没传的字段保持原值。
 *
 * 要把可空字段清掉时，用对应的 `clear*`。
 */
export type BookPatch = {
  /** 书名。 */
  title?: string;
  /** 副标题。 */
  subtitle?: string;
  /** 作者。 */
  author?: string;
  /** 出版社。 */
  publisher?: string;
  /** ISBN。 */
  isbn?: string;
  /** 阅读状态。 */
  status?: BookStatus;
  /** 阅读进度，0 到 1。 */
  progress?: number;
  /** 当前页。 */
  currentPage?: number;
  /** 总页数。 */
  totalPages?: number;
  /** 评分。 */
  rating?: number;
  /** 开始阅读时间，Unix 毫秒。 */
  startedAt?: number;
  /** 读完时间，Unix 毫秒。 */
  finishedAt?: number;
  /** 书架内排序。 */
  sort?: number;
  /** 扩展字段。有值时必须是 JSON 对象。 */
  extra?: Record<string, unknown>;
  /** 清掉当前页。 */
  clearCurrentPage?: boolean;
  /** 清掉总页数。 */
  clearTotalPages?: boolean;
  /** 清掉评分。 */
  clearRating?: boolean;
  /** 清掉开始阅读时间。 */
  clearStartedAt?: boolean;
  /** 清掉读完时间。 */
  clearFinishedAt?: boolean;
  /** 清掉扩展字段。 */
  clearExtra?: boolean;
};

/** 一条书摘或读书笔记。时间都是 Unix 毫秒。 */
export type BookNote = {
  /** 笔记 id。 */
  id: string;
  /** 所属书籍。 */
  bookId: string;
  /** 类型。 */
  kind: BookNoteKind;
  /** 发生时间，Unix 毫秒。 */
  occurredAt: number;
  /** 标题。空字符串表示未填。 */
  title: string;
  /** 正文。 */
  body: string;
  /** 章节。空字符串表示未填。 */
  chapter: string;
  /** 书内位置。空字符串表示未填。 */
  location: string;
  /** 是否高亮。 */
  highlight: boolean;
  /** 尚未定型的扩展字段。空表示没有扩展；有值时是 JSON 对象。 */
  extra: Record<string, unknown> | null;
  /** 附件。 */
  uploads: BookUpload[];
  /** 创建时间，Unix 毫秒。 */
  createdAt: number;
  /** 更新时间，Unix 毫秒。 */
  updatedAt: number;
};

/** 新建书摘或笔记。省略的字段用默认值。 */
export type BookNoteInput = {
  /** 所属书籍。 */
  bookId: string;
  /** 类型。 */
  kind: BookNoteKind;
  /** 发生时间，Unix 毫秒。省略时用当前时间。 */
  occurredAt?: number | null;
  /** 标题。 */
  title?: string;
  /** 正文。 */
  body?: string;
  /** 章节。 */
  chapter?: string;
  /** 书内位置。 */
  location?: string;
  /** 是否高亮。 */
  highlight?: boolean;
  /** 扩展字段。有值时必须是 JSON 对象。 */
  extra?: Record<string, unknown> | null;
};

/**
 * 更新书摘或笔记。没传的字段保持原值。
 *
 * 要把扩展字段清掉时，用 `clearExtra`。
 */
export type BookNotePatch = {
  /** 类型。 */
  kind?: BookNoteKind;
  /** 发生时间，Unix 毫秒。 */
  occurredAt?: number;
  /** 标题。 */
  title?: string;
  /** 正文。 */
  body?: string;
  /** 章节。 */
  chapter?: string;
  /** 书内位置。 */
  location?: string;
  /** 是否高亮。 */
  highlight?: boolean;
  /** 扩展字段。有值时必须是 JSON 对象。 */
  extra?: Record<string, unknown>;
  /** 清掉扩展字段。 */
  clearExtra?: boolean;
};
