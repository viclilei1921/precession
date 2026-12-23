import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from '@/components/button';
import { ErrorText } from '@/components/error-text';
import { PasswordInput } from '@/components/password-input';
import { useCreateDb, useUnlockDb } from '../queries';
import styles from './unlock-panel.module.css';

type UnlockPanelProps = {
  /** 加密库是否已经建过。没建过时显示建库表单 */
  exists: boolean;
};

/** 嵌在页面正文里的解锁或建库表单。成功后会话缓存变化，门禁自动放行。 */
export function UnlockPanel({ exists }: UnlockPanelProps) {
  const { t } = useTranslation('session');
  const [password, setPassword] = useState('');
  const [passwordConfirm, setPasswordConfirm] = useState('');
  const createDb = useCreateDb();
  const unlockDb = useUnlockDb();
  const mutation = exists ? unlockDb : createDb;

  return (
    <form
      className={styles.card}
      onSubmit={(event) => {
        event.preventDefault();
        if (exists) {
          unlockDb.mutate(password);
        } else {
          createDb.mutate({ password, passwordConfirm });
        }
      }}
    >
      <h2 className={styles.title}>{exists ? t('unlockTitle') : t('createTitle')}</h2>
      <p className={styles.hint}>{exists ? t('unlockHint') : t('createHint')}</p>
      <PasswordInput
        label={t('password')}
        autoComplete={exists ? 'current-password' : 'new-password'}
        autoFocus
        value={password}
        onChange={(event) => setPassword(event.currentTarget.value)}
      />
      {exists ? null : (
        <PasswordInput
          label={t('passwordConfirm')}
          autoComplete="new-password"
          value={passwordConfirm}
          onChange={(event) => setPasswordConfirm(event.currentTarget.value)}
        />
      )}
      <ErrorText error={mutation.error} />
      <Button type="submit" variant="primary" block disabled={mutation.isPending}>
        {exists ? t('unlock') : t('create')}
      </Button>
    </form>
  );
}
