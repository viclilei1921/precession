import { call } from '../invoke';
import type {
  Growth,
  GrowthInput,
  GrowthMeasure,
  GrowthMeasureInput,
  GrowthMeasurePatch,
  GrowthPatch,
  GrowthQuery
} from './type';

export type * from './type';

/**
 * 列出未删除的成长记录。不传条件时返回全部。
 *
 * @param [query] 成员、类型、时间范围和高亮。省略时列出全部。
 * @returns 成长记录列表。
 */
export function listGrowths(query?: GrowthQuery) {
  return call<Growth[]>('growth_list', { query: query ?? null });
}

/**
 * 读取一条成长记录。
 *
 * @param id 成长记录 id。
 * @returns 成长记录详情。
 */
export function getGrowth(id: string) {
  return call<Growth>('growth_get', { id });
}

/**
 * 新建成长记录。标题去掉首尾空白后不能为空。
 *
 * @param input 成长记录内容。
 * @returns 新建后的成长记录。
 */
export function createGrowth(input: GrowthInput) {
  return call<Growth>('growth_create', { input });
}

/**
 * 更新成长记录。没传的字段保持原值。
 *
 * @param id 成长记录 id。
 * @param patch 要改的字段。
 * @returns 更新后的成长记录。
 */
export function updateGrowth(id: string, patch: GrowthPatch) {
  return call<Growth>('growth_update', { id, patch });
}

/**
 * 软删成长记录，并清掉共用引用。
 *
 * @param id 成长记录 id。
 * @returns 删除完成。
 */
export function deleteGrowth(id: string) {
  return call<void>('growth_delete', { id });
}

/**
 * 按成员列出未删除的测量。
 *
 * @param memberId 成员 id。
 * @returns 测量列表。
 */
export function listGrowthMeasures(memberId: string) {
  return call<GrowthMeasure[]>('growth_measure_list', { memberId });
}

/**
 * 读取一条测量。
 *
 * @param id 测量 id。
 * @returns 测量详情。
 */
export function getGrowthMeasure(id: string) {
  return call<GrowthMeasure>('growth_measure_get', { id });
}

/**
 * 新建一次身高体重。身高、体重必须大于 0。
 *
 * @param input 测量内容。
 * @returns 新建后的测量。
 */
export function createGrowthMeasure(input: GrowthMeasureInput) {
  return call<GrowthMeasure>('growth_measure_create', { input });
}

/**
 * 更新一次身高体重。没传的字段保持原值。
 *
 * @param id 测量 id。
 * @param patch 要改的字段。
 * @returns 更新后的测量。
 */
export function updateGrowthMeasure(id: string, patch: GrowthMeasurePatch) {
  return call<GrowthMeasure>('growth_measure_update', { id, patch });
}

/**
 * 软删一次身高体重。
 *
 * @param id 测量 id。
 * @returns 删除完成。
 */
export function deleteGrowthMeasure(id: string) {
  return call<void>('growth_measure_delete', { id });
}
