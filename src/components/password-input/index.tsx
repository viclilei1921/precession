import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import type { TextFieldProps } from '../text-field';
import { TextField } from '../text-field';
import styles from './index.module.css';

export type PasswordInputProps = Omit<TextFieldProps, 'type' | 'suffix'>;

export function PasswordInput(props: PasswordInputProps) {
  const { t } = useTranslation();
  const [visible, setVisible] = useState(false);

  return (
    <TextField
      {...props}
      type={visible ? 'text' : 'password'}
      suffix={
        <button
          type="button"
          className={styles.toggle}
          aria-pressed={visible}
          onClick={() => setVisible((value) => !value)}
        >
          {visible ? t('action.hide') : t('action.show')}
        </button>
      }
    />
  );
}
