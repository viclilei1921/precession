import { useQuery } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { ErrorText } from '@/components/error-text';
import { sessionQuery } from '../queries';
import { UnlockPanel } from './unlock-panel';

/**
 * 加密库门禁。已解锁时渲染 `children`，否则在原地显示解锁或建库表单。
 * 读数据库的查询都放在 `children` 里，未解锁时不会发出去。
 */
export function RequireUnlocked({ children }: { children: ReactNode }) {
  const session = useQuery(sessionQuery);

  if (session.isPending) {
    return null;
  }

  if (session.isError) {
    return <ErrorText error={session.error} />;
  }

  if (!session.data.unlocked) {
    return <UnlockPanel exists={session.data.exists} />;
  }

  return children;
}
