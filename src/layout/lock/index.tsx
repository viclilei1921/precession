import { useEffect, useState, type ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { dbStatus } from '@/bridge/db';
import { useAppStore } from '@/store/app';
import { errorMessage } from '@/utils/error';
import { CreateView } from './create';
import styles from './index.module.css';
import { UnlockView } from './unlock';

/** 启动时读一次档案状态。书库和设置不依赖它。 */
export function BootDb() {
  const setDbStatus = useAppStore((state) => state.setDbStatus);

  useEffect(() => {
    let cancelled = false;
    dbStatus()
      .then((next) => {
        if (!cancelled) {
          setDbStatus(next);
        }
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, [setDbStatus]);

  return null;
}

/** 挡住需要档案的页面。侧栏和标题栏仍在外面。 */
export function VaultGate({ children }: { children: ReactNode }) {
  const { t } = useTranslation('lock');
  const status = useAppStore((state) => state.dbStatus);
  const setDbStatus = useAppStore((state) => state.setDbStatus);
  const [bootError, setBootError] = useState('');

  async function refresh() {
    const next = await dbStatus();
    setDbStatus(next);
    setBootError('');
    return next;
  }

  useEffect(() => {
    if (status) {
      return;
    }
    let cancelled = false;
    dbStatus()
      .then((next) => {
        if (!cancelled) {
          setDbStatus(next);
          setBootError('');
        }
      })
      .catch((error: unknown) => {
        if (!cancelled) {
          setBootError(errorMessage(error));
        }
      });
    return () => {
      cancelled = true;
    };
  }, [setDbStatus, status]);

  if (bootError) {
    return (
      <main className={styles.gate}>
        <h1>{t('app.title')}</h1>
        <p className={styles.error}>{bootError}</p>
      </main>
    );
  }

  if (!status) {
    return (
      <main className={styles.gate}>
        <h1>{t('app.title')}</h1>
        <p className={styles.muted}>{t('app.loading')}</p>
      </main>
    );
  }

  if (status.unlocked) {
    return children;
  }

  if (!status.exists) {
    return <CreateView onDone={refresh} />;
  }

  return <UnlockView onDone={refresh} />;
}
