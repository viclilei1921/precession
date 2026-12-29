/**
 * 计划状态。
 *
 * - `draft`: 草稿
 * - `scheduled`: 已安排
 * - `done`: 已完成
 */
export type PlanStatus = 'draft' | 'scheduled' | 'done';

/** 计划里的一步。 */
export type PlanStep = {
  /** 步骤 id。 */
  id: string;
  /** 步骤标题。 */
  title: string;
  /** 是否已完成。 */
  done: boolean;
  /** 在该计划步骤中的顺序，从 0 起。 */
  sort: number;
};

/** 写入步骤。保存时整份替换，顺序按数组位置。 */
export type PlanStepInput = {
  /** 步骤标题。去掉首尾空白后不能为空。 */
  title: string;
  /** 是否已完成。 */
  done: boolean;
};

/** 重复规则。只存规则，不生成实例。 */
export type PlanRepeat = {
  /** 规则 id。 */
  id: string;
  /**
   * 重复种类。
   *
   * - `daily`: 每天
   * - `weekly`: 每周
   * - `monthly`: 每月
   * - `yearly`: 每年
   */
  kind: string;
  /** 每隔多少个周期重复一次，至少为 1。 */
  interval: number;
  /** 每周重复时的星期，逗号分隔，例如 `1,3`。 */
  weekdays: string;
  /** 重复截止时间，Unix 毫秒。空表示不截止。 */
  untilAt: number | null;
};

/** 写入重复规则。保存时整份替换。 */
export type PlanRepeatInput = {
  /**
   * 重复种类。
   *
   * - `daily`: 每天
   * - `weekly`: 每周
   * - `monthly`: 每月
   * - `yearly`: 每年
   */
  kind: string;
  /** 每隔多少个周期重复一次，至少为 1。省略时为 1。 */
  interval?: number;
  /** 每周重复时的星期，逗号分隔，例如 `1,3`。 */
  weekdays?: string;
  /** 重复截止时间，Unix 毫秒。空表示不截止。 */
  untilAt?: number | null;
};

/** 一条提醒。本期只落库，不发系统通知。 */
export type PlanReminder = {
  /** 提醒 id。 */
  id: string;
  /** 提醒时间，Unix 毫秒。 */
  remindAt: number;
  /** 提醒备注。 */
  note: string;
  /** 是否已经触发。 */
  triggered: boolean;
  /** 触发时间，Unix 毫秒。未触发时为空。 */
  triggeredAt: number | null;
  /** 创建时间，Unix 毫秒。 */
  createdAt: number;
};

/** 写入提醒。保存时整份替换。 */
export type PlanReminderInput = {
  /** 提醒时间，Unix 毫秒。 */
  remindAt: number;
  /** 提醒备注。 */
  note?: string;
};

/** 计划上的一条评论。 */
export type PlanComment = {
  /** 评论 id。 */
  id: string;
  /** 评论正文。 */
  body: string;
  /** 创建时间，Unix 毫秒。 */
  createdAt: number;
  /** 更新时间，Unix 毫秒。 */
  updatedAt: number;
};

/** 挂在计划上的附件。 */
export type PlanUpload = {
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

/**
 * 一条计划。
 *
 * 列表不带评论，详情带评论。时间都是 Unix 毫秒。
 */
export type Plan = {
  /** 计划 id。 */
  id: string;
  /** 标题。 */
  title: string;
  /** 正文。 */
  body: string;
  /** 状态。 */
  status: PlanStatus;
  /** 优先级。 */
  priority: number;
  /** 安排时间。空表示还没排期。 */
  scheduledAt: number | null;
  /** 截止时间。空表示没有截止。 */
  dueAt: number | null;
  /** 完成时间。未完成时为空。 */
  completedAt: number | null;
  /** 完成时写下的结果。 */
  result: string;
  /** 是否锁定。 */
  locked: boolean;
  /** 是否高亮。 */
  highlight: boolean;
  /** 所属清单。空表示不在任何清单里。 */
  groupId: string | null;
  /** 父计划。空表示这是顶层计划。 */
  parentId: string | null;
  /** 是否全天。 */
  allDay: boolean;
  /** 已归档。和软删分开。 */
  archived: boolean;
  /** 同一清单内的排序。 */
  sort: number;
  /** 时区。 */
  timeZone: string;
  /** 尚未定型的扩展字段。空表示没有扩展；有值时是 JSON 对象。 */
  extra: Record<string, unknown> | null;
  /** 步骤。 */
  steps: PlanStep[];
  /** 成员 id。 */
  memberIds: string[];
  /** 标签 id。 */
  tagIds: string[];
  /** 地点 id。 */
  placeIds: string[];
  /** 重复规则。没有重复时为空。 */
  repeat: PlanRepeat | null;
  /** 提醒。 */
  reminders: PlanReminder[];
  /** 附件。 */
  uploads: PlanUpload[];
  /** 评论。详情才有，列表里是空数组。 */
  comments: PlanComment[];
  /** 创建时间，Unix 毫秒。 */
  createdAt: number;
  /** 更新时间，Unix 毫秒。 */
  updatedAt: number;
};

/**
 * 列出计划的条件。
 *
 * `from` 含、`to` 不含。
 */
export type PlanQuery = {
  /** 开始时间，Unix 毫秒，含该时刻。 */
  from?: number;
  /** 结束时间，Unix 毫秒，不含该时刻。 */
  to?: number;
  /** 只列出该清单里的计划。 */
  groupId?: string;
};

/** 新建计划。省略的字段用默认值。 */
export type PlanInput = {
  /** 标题。去掉首尾空白后不能为空。 */
  title: string;
  /** 正文。 */
  body?: string;
  /** 状态。省略时为 `draft`。 */
  status?: PlanStatus;
  /** 优先级。 */
  priority?: number;
  /** 安排时间，Unix 毫秒。 */
  scheduledAt?: number | null;
  /** 截止时间，Unix 毫秒。 */
  dueAt?: number | null;
  /** 完成结果。 */
  result?: string;
  /** 是否锁定。 */
  locked?: boolean;
  /** 是否高亮。 */
  highlight?: boolean;
  /** 所属清单。 */
  groupId?: string | null;
  /** 父计划。 */
  parentId?: string | null;
  /** 是否全天。 */
  allDay?: boolean;
  /** 是否归档。 */
  archived?: boolean;
  /** 同一清单内的排序。 */
  sort?: number;
  /** 时区。 */
  timeZone?: string;
  /** 扩展字段。有值时必须是 JSON 对象。 */
  extra?: Record<string, unknown> | null;
  /** 步骤。保存时整份替换，顺序按数组位置。 */
  steps?: PlanStepInput[];
  /** 成员 id。 */
  memberIds?: string[];
  /** 标签 id。 */
  tagIds?: string[];
  /** 地点 id。 */
  placeIds?: string[];
  /** 重复规则。 */
  repeat?: PlanRepeatInput | null;
  /** 提醒。保存时整份替换。 */
  reminders?: PlanReminderInput[];
};

/**
 * 更新计划。没传的字段保持原值。
 *
 * 要把可空字段清掉时，用对应的 `clear*`。
 */
export type PlanPatch = {
  /** 标题。 */
  title?: string;
  /** 正文。 */
  body?: string;
  /** 状态。 */
  status?: PlanStatus;
  /** 优先级。 */
  priority?: number;
  /** 安排时间，Unix 毫秒。 */
  scheduledAt?: number;
  /** 截止时间，Unix 毫秒。 */
  dueAt?: number;
  /** 完成结果。 */
  result?: string;
  /** 是否锁定。 */
  locked?: boolean;
  /** 是否高亮。 */
  highlight?: boolean;
  /** 所属清单。 */
  groupId?: string;
  /** 父计划。 */
  parentId?: string;
  /** 是否全天。 */
  allDay?: boolean;
  /** 是否归档。 */
  archived?: boolean;
  /** 同一清单内的排序。 */
  sort?: number;
  /** 时区。 */
  timeZone?: string;
  /** 扩展字段。有值时必须是 JSON 对象。 */
  extra?: Record<string, unknown>;
  /** 步骤。传入时整份替换，顺序按数组位置。 */
  steps?: PlanStepInput[];
  /** 成员 id。传入时整份替换。 */
  memberIds?: string[];
  /** 标签 id。传入时整份替换。 */
  tagIds?: string[];
  /** 地点 id。传入时整份替换。 */
  placeIds?: string[];
  /** 重复规则。传入时整份替换。 */
  repeat?: PlanRepeatInput;
  /** 提醒。传入时整份替换。 */
  reminders?: PlanReminderInput[];
  /** 清掉安排时间。 */
  clearScheduledAt?: boolean;
  /** 清掉截止时间。 */
  clearDueAt?: boolean;
  /** 把计划移出清单。 */
  clearGroupId?: boolean;
  /** 取消父计划。 */
  clearParentId?: boolean;
  /** 清掉扩展字段。 */
  clearExtra?: boolean;
};

/** 计划清单。 */
export type PlanGroup = {
  /** 清单 id。 */
  id: string;
  /** 名称。 */
  name: string;
  /** 颜色。 */
  color: string;
  /** 系统清单。不能删除。 */
  system: boolean;
  /** 排序。 */
  sort: number;
  /** 创建时间，Unix 毫秒。 */
  createdAt: number;
  /** 更新时间，Unix 毫秒。 */
  updatedAt: number;
};

/** 新建清单。省略的字段用默认值。 */
export type PlanGroupInput = {
  /** 名称。去掉首尾空白后不能为空。未删除的名称不能重复。 */
  name: string;
  /** 颜色。 */
  color?: string;
  /** 是否系统清单。 */
  system?: boolean;
  /** 排序。 */
  sort?: number;
};

/** 更新清单。没传的字段保持原值。 */
export type PlanGroupPatch = {
  /** 名称。 */
  name?: string;
  /** 颜色。 */
  color?: string;
  /** 排序。 */
  sort?: number;
};
