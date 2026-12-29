import { call } from '../invoke';
import type { Setting } from './type';

export type * from './type';

/**
 * 按键列表读取明文设置。没有的键不会出现在结果里。不传或空列表时返回全部。
 *
 * @param [keys] 要读取的键。省略时返回全部。
 * @returns 已存在的设置。
 */
export function loadSettings(keys?: string[]) {
  return call<Setting[]>('setting_load', { keys: keys ?? null });
}

/**
 * 写入一条明文设置。键去掉首尾空白后不能为空。
 *
 * @param key 设置键。
 * @param value JSON 值。
 * @returns 写入后的设置。
 */
export function saveSetting(key: string, value: unknown) {
  return call<Setting>('setting_save', { key, value });
}
