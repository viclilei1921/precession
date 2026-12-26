import type { QueryClient } from '@tanstack/react-query';
import { queryOptions, useMutation, useQueryClient } from '@tanstack/react-query';
import type { DbStatus } from '@/bridge';
import { InvokeDbCreate, InvokeDbLock, InvokeDbStatus, InvokeDbUnlock, isAppError } from '@/bridge';

const SESSION_KEY = ['session'] as const;

/** 加密库状态。只在建库、解锁、锁定时变化，由下面的变更直接写回，不自动过期。 */
export const sessionQuery = queryOptions({
  queryKey: SESSION_KEY,
  queryFn: InvokeDbStatus,
  staleTime: Number.POSITIVE_INFINITY
});

function setStatus(queryClient: QueryClient, status: DbStatus) {
  queryClient.setQueryData(sessionQuery.queryKey, status);
}

/** 标成已锁定，并清掉除会话外的全部查询缓存，内存里不留解密过的记录。 */
function markLocked(queryClient: QueryClient) {
  setStatus(queryClient, { exists: true, unlocked: false });
  queryClient.removeQueries({ predicate: (query) => query.queryKey[0] !== SESSION_KEY[0] });
}

/**
 * 任何查询或变更收到「未解锁」时，把会话标成已锁定。
 * 门禁组件随之换成解锁表单，页面不用各自处理这个错误。应用启动时调用一次。
 */
export function bindSession(queryClient: QueryClient) {
  const onError = (error: unknown) => {
    if (isAppError(error, 'common.locked')) {
      // 缓存正在派发事件，等这一轮结束再改。
      queueMicrotask(() => markLocked(queryClient));
    }
  };

  queryClient.getQueryCache().subscribe((event) => {
    if (event.type === 'updated' && event.action.type === 'error') {
      onError(event.action.error);
    }
  });
  queryClient.getMutationCache().subscribe((event) => {
    if (event.type === 'updated' && event.action.type === 'error') {
      onError(event.action.error);
    }
  });
}

/** 建库。成功后 Rust 已留下解锁会话。 */
export function useCreateDb() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ password, passwordConfirm }: { password: string; passwordConfirm: string }) =>
      InvokeDbCreate(password, passwordConfirm),
    onSuccess: () => setStatus(queryClient, { exists: true, unlocked: true })
  });
}

/** 解锁。 */
export function useUnlockDb() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (password: string) => InvokeDbUnlock(password),
    onSuccess: () => setStatus(queryClient, { exists: true, unlocked: true })
  });
}

/** 锁定。停在当前页面，门禁组件会换成解锁表单。 */
export function useLockDb() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: InvokeDbLock,
    onSuccess: () => markLocked(queryClient)
  });
}
