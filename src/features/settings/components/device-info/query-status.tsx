import { useTranslation } from 'react-i18next';
import { ErrorText } from '@/components/error-text';
import styles from './index.module.css';

export function QueryStatus({ pending, error }: { pending: boolean; error: unknown }) {
  const { t } = useTranslation('settings');

  return (
    <>
      {pending ? <p className={styles.status}>{t('device.loading')}</p> : null}
      {error ? <ErrorText error={error} /> : null}
    </>
  );
}
