/** 一条明文设置。 */
export type Setting = {
  /** 设置键。 */
  key: string;
  /** JSON 值。 */
  value: unknown;
  /** 更新时间，Unix 毫秒。 */
  updatedAt: number;
};
