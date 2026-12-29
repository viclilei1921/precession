/**
 * 成长记录类型。
 *
 * - `milestone`: 里程碑
 * - `moment`: 瞬间
 */
export type GrowthKind = 'milestone' | 'moment';

/** 挂在成长记录上的附件。 */
export type GrowthUpload = {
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

/** 一条成长记录。时间都是 Unix 毫秒。 */
export type Growth = {
  /** 成长记录 id。 */
  id: string;
  /** 类型。 */
  kind: GrowthKind;
  /** 这条记录属于谁。 */
  memberId: string;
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
  /** 一起出现的成员。不含主体 `memberId`。 */
  memberIds: string[];
  /** 标签 id。 */
  tagIds: string[];
  /** 地点 id。 */
  placeIds: string[];
  /** 附件。 */
  uploads: GrowthUpload[];
  /** 创建时间，Unix 毫秒。 */
  createdAt: number;
  /** 更新时间，Unix 毫秒。 */
  updatedAt: number;
};

/**
 * 列出成长记录的条件。
 *
 * `from` 含、`to` 不含。
 */
export type GrowthQuery = {
  /** 只列出该成员的记录。省略时不限。 */
  memberId?: string;
  /** 只列出该类型。省略时不限类型。 */
  kind?: GrowthKind;
  /** 开始时间，Unix 毫秒，含该时刻。 */
  from?: number;
  /** 结束时间，Unix 毫秒，不含该时刻。 */
  to?: number;
  /** 是否只看高亮。省略时不限。 */
  highlight?: boolean;
};

/** 新建成长记录。省略的字段用默认值。 */
export type GrowthInput = {
  /** 类型。 */
  kind: GrowthKind;
  /** 这条记录属于谁。 */
  memberId: string;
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
  /** 一起出现的成员。不含主体 `memberId`。 */
  memberIds?: string[];
  /** 标签 id。 */
  tagIds?: string[];
  /** 地点 id。 */
  placeIds?: string[];
};

/**
 * 更新成长记录。没传的字段保持原值。
 *
 * 要把扩展字段清掉时，用 `clearExtra`。
 */
export type GrowthPatch = {
  /** 类型。 */
  kind?: GrowthKind;
  /** 这条记录属于谁。 */
  memberId?: string;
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
  /** 一起出现的成员。传入时整份替换。 */
  memberIds?: string[];
  /** 标签 id。传入时整份替换。 */
  tagIds?: string[];
  /** 地点 id。传入时整份替换。 */
  placeIds?: string[];
  /** 清掉扩展字段。 */
  clearExtra?: boolean;
};

/** 一次身高体重。身高和头围是毫米，体重是克。 */
export type GrowthMeasure = {
  /** 测量 id。 */
  id: string;
  /** 这次测量属于谁。 */
  memberId: string;
  /** 测量时间，Unix 毫秒。 */
  occurredAt: number;
  /** 身高，毫米。 */
  heightMm: number;
  /** 体重，克。 */
  weightG: number;
  /** 头围，毫米。空表示这次没量。 */
  headMm: number | null;
  /** 备注。空字符串表示未填。 */
  note: string;
  /** 尚未定型的扩展字段。空表示没有扩展；有值时是 JSON 对象。 */
  extra: Record<string, unknown> | null;
  /** 创建时间，Unix 毫秒。 */
  createdAt: number;
  /** 更新时间，Unix 毫秒。 */
  updatedAt: number;
};

/** 新建一次身高体重。身高、体重必须大于 0。 */
export type GrowthMeasureInput = {
  /** 这次测量属于谁。 */
  memberId: string;
  /** 测量时间，Unix 毫秒。省略时用当前时间。 */
  occurredAt?: number | null;
  /** 身高，毫米。必须大于 0。 */
  heightMm: number;
  /** 体重，克。必须大于 0。 */
  weightG: number;
  /** 头围，毫米。空表示这次没量。有值时必须大于 0。 */
  headMm?: number | null;
  /** 备注。 */
  note?: string;
  /** 扩展字段。有值时必须是 JSON 对象。 */
  extra?: Record<string, unknown> | null;
};

/**
 * 更新一次身高体重。没传的字段保持原值。
 *
 * 要把可空字段清掉时，用对应的 `clear*`。
 */
export type GrowthMeasurePatch = {
  /** 这次测量属于谁。 */
  memberId?: string;
  /** 测量时间，Unix 毫秒。 */
  occurredAt?: number;
  /** 身高，毫米。 */
  heightMm?: number;
  /** 体重，克。 */
  weightG?: number;
  /** 头围，毫米。 */
  headMm?: number;
  /** 备注。 */
  note?: string;
  /** 扩展字段。有值时必须是 JSON 对象。 */
  extra?: Record<string, unknown>;
  /** 清掉这次没量的头围。 */
  clearHeadMm?: boolean;
  /** 清掉扩展字段。 */
  clearExtra?: boolean;
};
