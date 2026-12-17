import { useCallback, useEffect, useState } from 'react';
import type { DbStatus } from '../../bridge';
import { dbErrorMessage, InvokeDbCreate, InvokeDbLock, InvokeDbStatus, InvokeDbUnlock } from '../../bridge';
import styles from './index.module.css';

export default function DbPanel() {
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

  const statusText = status === null ? '正在读取' : status.unlocked ? '已解锁' : status.exists ? '已锁定' : '未建库';

  return (
    <section className={styles.panel}>
      <h2>数据库</h2>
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
            密码
            <input
              type="password"
              autoComplete="new-password"
              value={password}
              onChange={(event) => setPassword(event.currentTarget.value)}
            />
          </label>
          <label className={styles.field}>
            再输入一次
            <input
              type="password"
              autoComplete="new-password"
              value={passwordConfirm}
              onChange={(event) => setPasswordConfirm(event.currentTarget.value)}
            />
          </label>
          <button type="submit" disabled={busy}>
            创建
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
            密码
            <input
              type="password"
              autoComplete="current-password"
              value={password}
              onChange={(event) => setPassword(event.currentTarget.value)}
            />
          </label>
          <button type="submit" disabled={busy}>
            解锁
          </button>
        </form>
      ) : null}
      {status?.unlocked ? (
        <button type="button" disabled={busy} onClick={() => void run(() => InvokeDbLock())}>
          锁定
        </button>
      ) : null}
      <p className={styles.message}>{message}</p>
    </section>
  );
}