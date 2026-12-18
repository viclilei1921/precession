import { useCallback, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import type { DbStatus } from '../../bridge';
import { dbErrorMessage, InvokeDbCreate, InvokeDbLock, InvokeDbStatus, InvokeDbUnlock } from '../../bridge';
import styles from './index.module.css';

export default function DbPanel() {
  const { t } = useTranslation('db');
  const [status, setStatus] = useState<DbStatus | null>(null);
  const [password, setPassword] = useState('');
  const [passwordConfirm, setPasswordConfirm] = useState('');
  const [message, setMessage] = useState('');
  const [busy, setBusy] = useState(false);

  const refresh = useCallback(async () => {
    setStatus(await InvokeDbStatus());
  }, []);

  useEffect(() => {
    refresh().catch((error: unknown) => {
      setMessage(dbErrorMessage(error));
    });
  }, [refresh]);

  async function run(action: () => Promise<void>) {
    setBusy(true);
    setMessage('');
    try {
      await action();
      setPassword('');
      setPasswordConfirm('');
      await refresh();
    } catch (error) {
      console.log(error);
      setMessage(dbErrorMessage(error));
    } finally {
      setBusy(false);
    }
  }

  const statusText =
    status === null
      ? t('status.reading')
      : status.unlocked
        ? t('status.unlocked')
        : status.exists
          ? t('status.locked')
          : t('status.missing');

  return (
    <section className={styles.panel}>
      <h2>{t('title')}</h2>
      <p>{statusText}</p>
      {status !== null && !status.exists ? (
        <form
          className={styles.fields}
          onSubmit={(event) => {
            event.preventDefault();
            void run(() => InvokeDbCreate(password, passwordConfirm));
          }}
        >
          <label className={styles.field}>
            {t('password')}
            <input
              type="password"
              autoComplete="new-password"
              value={password}
              onChange={(event) => setPassword(event.currentTarget.value)}
            />
          </label>
          <label className={styles.field}>
            {t('passwordConfirm')}
            <input
              type="password"
              autoComplete="new-password"
              value={passwordConfirm}
              onChange={(event) => setPasswordConfirm(event.currentTarget.value)}
            />
          </label>
          <button type="submit" disabled={busy}>
            {t('create')}
          </button>
        </form>
      ) : null}
      {status?.exists && !status.unlocked ? (
        <form
          className={styles.fields}
          onSubmit={(event) => {
            event.preventDefault();
            void run(() => InvokeDbUnlock(password));
          }}
        >
          <label className={styles.field}>
            {t('password')}
            <input
              type="password"
              autoComplete="current-password"
              value={password}
              onChange={(event) => setPassword(event.currentTarget.value)}
            />
          </label>
          <button type="submit" disabled={busy}>
            {t('unlock')}
          </button>
        </form>
      ) : null}
      {status?.unlocked ? (
        <button type="button" disabled={busy} onClick={() => void run(() => InvokeDbLock())}>
          {t('lock')}
        </button>
      ) : null}
      <p className={styles.message}>{message}</p>
    </section>
  );
}
