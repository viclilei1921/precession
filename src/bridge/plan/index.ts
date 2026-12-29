import { call } from '../invoke';
import type {
  Plan,
  PlanComment,
  PlanGroup,
  PlanGroupInput,
  PlanGroupPatch,
  PlanInput,
  PlanPatch,
  PlanQuery
} from './type';

export type * from './type';

/**
 * 列出未删除的计划。不传条件时返回全部。
 *
 * @param [query] 时间范围和清单。省略时列出全部。
 * @returns 计划列表。每条不带评论。
 */
export function listPlans(query?: PlanQuery) {
  return call<Plan[]>('plan_list', { query: query ?? null });
}

/**
 * 读取一条计划，带评论。
 *
 * @param id 计划 id。
 * @returns 计划详情。
 */
export function getPlan(id: string) {
  return call<Plan>('plan_get', { id });
}

/**
 * 新建计划。标题去掉首尾空白后不能为空。
 *
 * @param input 计划内容。
 * @returns 新建后的计划。
 */
export function createPlan(input: PlanInput) {
  return call<Plan>('plan_create', { input });
}

/**
 * 更新计划。没传的字段保持原值。
 *
 * @param id 计划 id。
 * @param patch 要改的字段。
 * @returns 更新后的计划。
 */
export function updatePlan(id: string, patch: PlanPatch) {
  return call<Plan>('plan_update', { id, patch });
}

/**
 * 把计划标成已完成，并记下完成时间。
 *
 * @param id 计划 id。
 * @param [result] 完成结果。省略时为空字符串。
 * @returns 完成后的计划。
 */
export function completePlan(id: string, result = '') {
  return call<Plan>('plan_complete', { id, result });
}

/**
 * 软删计划，并清掉步骤、重复、提醒、评论和共用引用。子计划的父引用会置空。
 *
 * @param id 计划 id。
 * @returns 删除完成。
 */
export function deletePlan(id: string) {
  return call<void>('plan_delete', { id });
}

/**
 * 列出未删除的清单。
 *
 * @returns 清单列表。
 */
export function listPlanGroups() {
  return call<PlanGroup[]>('plan_group_list');
}

/**
 * 新建清单。未删除的名称不能重复。
 *
 * @param input 清单内容。
 * @returns 新建后的清单。
 */
export function createPlanGroup(input: PlanGroupInput) {
  return call<PlanGroup>('plan_group_create', { input });
}

/**
 * 更新清单。没传的字段保持原值。
 *
 * @param id 清单 id。
 * @param patch 要改的字段。
 * @returns 更新后的清单。
 */
export function updatePlanGroup(id: string, patch: PlanGroupPatch) {
  return call<PlanGroup>('plan_group_update', { id, patch });
}

/**
 * 软删清单，并把其中计划的清单引用置空。系统清单不能删。
 *
 * @param id 清单 id。
 * @returns 删除完成。
 */
export function deletePlanGroup(id: string) {
  return call<void>('plan_group_delete', { id });
}

/**
 * 给计划加一条评论。正文去掉首尾空白后不能为空。
 *
 * @param planId 计划 id。
 * @param body 评论正文。
 * @returns 新建后的评论。
 */
export function createPlanComment(planId: string, body: string) {
  return call<PlanComment>('plan_comment_create', { planId, body });
}

/**
 * 改一条评论。正文去掉首尾空白后不能为空。
 *
 * @param id 评论 id。
 * @param body 评论正文。
 * @returns 更新后的评论。
 */
export function updatePlanComment(id: string, body: string) {
  return call<PlanComment>('plan_comment_update', { id, body });
}

/**
 * 删一条评论。
 *
 * @param id 评论 id。
 * @returns 删除完成。
 */
export function deletePlanComment(id: string) {
  return call<void>('plan_comment_delete', { id });
}
