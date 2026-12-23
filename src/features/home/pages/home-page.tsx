import { useTranslation } from 'react-i18next';
import { Page } from '@/components/page';
import styles from './home-page.module.css';

export function HomePage() {
  const { t } = useTranslation('home');

  return (
    <Page title={t('title')}>
      <p className={styles.intro}>{t('intro')}</p>
    </Page>
  );
}
