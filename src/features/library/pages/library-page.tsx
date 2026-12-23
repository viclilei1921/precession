import { useTranslation } from 'react-i18next';
import { EmptyState, Page } from '@/components/page';
import { RequireUnlocked } from '@/features/session';

export function LibraryPage() {
  const { t } = useTranslation('library');

  return (
    <Page title={t('title')}>
      <RequireUnlocked>
        <EmptyState>{t('empty')}</EmptyState>
      </RequireUnlocked>
    </Page>
  );
}
