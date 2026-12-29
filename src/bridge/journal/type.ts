/**
 * 手记类型。
 *
 * - `diary`: 日记
 * - `spark`: 灵感
 * - `writing`: 写作
 */
export type JournalKind = 'diary' | 'spark' | 'writing';

/**
 * 手记流转种类。
 *
 * - `spark_to_writing`: 灵感到写作
 * - `writing_to_diary`: 写作到日记
 */
export type JournalLinkKind = 'spark_to_writing' | 'writing_to_diary';

/** 挂在手记上的附件。 */
export type JournalUpload = {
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

/** 手记之间的流转。灵感到写作，写作到日记。 */
export type JournalLink = {
  /** 流转 id。 */
  id: string;
  /** 来源手记。 */
  fromId: string;
  /** 目标手记。 */
  toId: string;
  /** 流转种类。 */
  kind: JournalLinkKind;
  /** 创建时间，Unix 毫秒。 */
  createdAt: number;
};

/**
 * 一条手记。
 *
 * 列表不带流转，详情带流转。时间都是 Unix 毫秒。
 */
export type Journal = {
  /** 手记 id。 */
  id: string;
  /** 类型。 */
  kind: JournalKind;
  /** 发生时间，Unix 毫秒。 */
  occurredAt: number;
  /** 标题。 */
  title: string;
  /** 正文。 */
  body: string;
  /** 心情。空字符串表示未填。 */
  mood: string;
  /** 是否锁定。 */
  locked: boolean;
  /** 是否高亮。 */
  highlight: boolean;
  /** 尚未定型的扩展字段。空表示没有扩展；有值时是 JSON 对象。 */
  extra: Record<string, unknown> | null;
  /** 成员 id。 */
  memberIds: string[];
  /** 标签 id。 */
  tagIds: string[];
  /** 地点 id。 */
  placeIds: string[];
  /** 附件。 */
  uploads: JournalUpload[];
  /** 流转。详情才有，列表里是空数组。 */
  links: JournalLink[];
  /** 创建时间，Unix 毫秒。 */
  createdAt: number;
  /** 更新时间，Unix 毫秒。 */
  updatedAt: number;
};

/**
 * 列出手记的条件。
 *
 * `from` 含、`to` 不含。
 */
export type JournalQuery = {
  /** 只列出该类型。省略时不限类型。 */
  kind?: JournalKind;
  /** 开始时间，Unix 毫秒，含该时刻。 */
  from?: number;
  /** 结束时间，Unix 毫秒，不含该时刻。 */
  to?: number;
  /** 是否只看高亮。省略时不限。 */
  highlight?: boolean;
};

/** 新建手记。省略的字段用默认值。 */
export type JournalInput = {
  /** 类型。 */
  kind: JournalKind;
  /** 发生时间，Unix 毫秒。省略时用当前时间。 */
  occurredAt?: number | null;
  /** 标题。去掉首尾空白后不能为空。 */
  title: string;
  /** 正文。 */
  body?: string;
  /** 心情。 */
  mood?: string;
  /** 是否锁定。 */
  locked?: boolean;
  /** 是否高亮。 */
  highlight?: boolean;
  /** 扩展字段。有值时必须是 JSON 对象。 */
  extra?: Record<string, unknown> | null;
  /** 成员 id。 */
  memberIds?: string[];
  /** 标签 id。 */
  tagIds?: string[];
  /** 地点 id。 */
  placeIds?: string[];
};

/**
 * 更新手记。没传的字段保持原值。
 *
 * 要把扩展字段清掉时，用 `clearExtra`。
 */
export type JournalPatch = {
  /** 类型。 */
  kind?: JournalKind;
  /** 发生时间，Unix 毫秒。 */
  occurredAt?: number;
  /** 标题。 */
  title?: string;
  /** 正文。 */
  body?: string;
  /** 心情。 */
  mood?: string;
  /** 是否锁定。 */
  locked?: boolean;
  /** 是否高亮。 */
  highlight?: boolean;
  /** 扩展字段。有值时必须是 JSON 对象。 */
  extra?: Record<string, unknown>;
  /** 成员 id。传入时整份替换。 */
  memberIds?: string[];
  /** 标签 id。传入时整份替换。 */
  tagIds?: string[];
  /** 地点 id。传入时整份替换。 */
  placeIds?: string[];
  /** 清掉扩展字段。 */
  clearExtra?: boolean;
};
