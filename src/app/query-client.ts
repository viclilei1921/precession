import { QueryClient } from '@tanstack/react-query';
import { bindSession } from '@/features/session';

/**
 * 数据都来自本机 Rust 进程。失败多半是确定的错误码，重试没有意义；
 * 窗口切回来时数据也不会在别处变化，不必重取。
 */
export const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      retry: false,
      refetchOnWindowFocus: false,
      refetchOnReconnect: false
    },
    mutations: {
      retry: false
    }
  }
});

bindSession(queryClient);
