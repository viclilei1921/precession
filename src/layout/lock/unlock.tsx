import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { dbUnlock } from '@/bridge/db';
import { Button } from '@/components/button';
import { PasswordInput } from '@/components/password-input';
import { errorMessage } from '@/utils/error';
import styles from './index.module.css';

type UnlockViewProps = {
  onDone: () => Promise<unknown>;
};

/** 用档案密码解锁。 */
export function UnlockView({ onDone }: UnlockViewProps) {
  const { t } = useTranslation('lock');
  const [password, setPassword] = useState('');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const [passwordInvalid, setPasswordInvalid] = useState(false);

  async function submit() {
    setBusy(true);
    setError('');
    setPasswordInvalid(false);
    try {
      await dbUnlock(password);
      await onDone();
    } catch (err) {
      setPasswordInvalid(true);
      setError(errorMessage(err));
    } finally {
      setPassword('');
      setBusy(false);
    }
  }

  return (
    <main className={styles.gate}>
      <h1>{t('unlock.title')}</h1>
      <p className={styles.muted}>{t('unlock.subtitlePassword')}</p>
      <form
        className={styles.form}
        aria-describedby={error && !passwordInvalid ? 'unlock-error' : undefined}
        onSubmit={(event) => {
          event.preventDefault();
          if (!busy) {
            void submit();
          }
        }}
      >
        <div className={styles.field}>
          <PasswordInput
            id="unlock-password"
            label={t('unlock.password')}
            autoComplete="current-password"
            value={password}
            disabled={busy}
            aria-invalid={passwordInvalid ? true : undefined}
            aria-describedby={passwordInvalid ? 'unlock-error' : undefined}
            onChange={(event) => {
              setPassword(event.currentTarget.value);
              setPasswordInvalid(false);
              setError((current) => (passwordInvalid ? '' : current));
            }}
          />
        </div>
        <p id="unlock-error" className={styles.fieldError} aria-live="polite">
          {error}
        </p>
        <Button type="submit" className={styles.submit} disabled={busy}>
          {busy ? t('unlock.unlocking') : t('unlock.unlock')}
        </Button>
      </form>
    </main>
  );
}
