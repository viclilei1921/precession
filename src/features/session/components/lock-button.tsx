import { useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';
import { Button } from '@/components/button';
import { ErrorText } from '@/components/error-text';
import { sessionQuery, useLockDb } from '../queries';

/** 只在已解锁时出现。 */
export function LockButton() {
  const { t } = useTranslation('session');
  const session = useQuery(sessionQuery);
  const lockDb = useLockDb();

  if (!session.data?.unlocked) {
    return null;
  }

  return (
    <>
      <ErrorText error={lockDb.error} />
      <Button variant="ghost" block disabled={lockDb.isPending} onClick={() => lockDb.mutate()}>
        {t('lock')}
      </Button>
    </>
  );
}
