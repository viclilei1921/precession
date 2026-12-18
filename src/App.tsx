import { useTranslation } from 'react-i18next';
import styles from './app.module.css';
import DbPanel from './features/db';

export default function App() {
  const { t } = useTranslation();

  return (
    <div className={styles.app}>
      <h1>{t('welcome')}</h1>
      <DbPanel />
    </div>
  );
}
