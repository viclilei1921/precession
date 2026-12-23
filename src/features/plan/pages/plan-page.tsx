import { useTranslation } from 'react-i18next';
import { EmptyState, Page } from '@/components/page';
import { RequireUnlocked } from '@/features/session';

export function PlanPage() {
  const { t } = useTranslation('plan');

  return (
    <Page title={t('title')}>
      <RequireUnlocked>
        <EmptyState>{t('empty')}</EmptyState>
      </RequireUnlocked>
    </Page>
  );
}
