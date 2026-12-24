import { queryOptions, useMutation, useQueryClient } from '@tanstack/react-query';
import type { PlanInput, PlanQuery } from '@/bridge/plan';
import { completePlan, createPlan, deletePlan, listPlans } from '@/bridge/plan';

const PLAN_KEY = ['plan'] as const;

/**
 * 计划列表。解锁后才读。
 *
 * @param [query] 筛选条件。省略时列出全部。
 * @returns 计划列表的查询选项。
 */
export function planListQuery(query: PlanQuery = {}) {
  return queryOptions({
    queryKey: [...PLAN_KEY, 'list', query],
    queryFn: () => listPlans(query)
  });
}

/**
 * 计划有变动时，让列表重新读取。
 *
 * @param queryClient 当前查询客户端。
 * @returns 失效完成后的 Promise。
 */
function invalidatePlans(queryClient: ReturnType<typeof useQueryClient>) {
  return queryClient.invalidateQueries({ queryKey: PLAN_KEY });
}

/**
 * 新建计划。成功后刷新列表。
 *
 * @returns 新建计划的变更。
 */
export function useCreatePlan() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: PlanInput) => createPlan(input),
    onSuccess: () => invalidatePlans(queryClient)
  });
}

/**
 * 把计划标成已完成。成功后刷新列表。
 *
 * @returns 完成计划的变更。
 */
export function useCompletePlan() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => completePlan(id),
    onSuccess: () => invalidatePlans(queryClient)
  });
}

/**
 * 删除计划。成功后刷新列表。
 *
 * @returns 删除计划的变更。
 */
export function useDeletePlan() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => deletePlan(id),
    onSuccess: () => invalidatePlans(queryClient)
  });
}
