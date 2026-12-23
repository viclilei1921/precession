import clsx from 'clsx';
import type { ButtonHTMLAttributes } from 'react';
import styles from './index.module.css';

export type ButtonVariant = 'primary' | 'secondary' | 'ghost' | 'danger';

export type ButtonProps = ButtonHTMLAttributes<HTMLButtonElement> & {
  variant?: ButtonVariant;
  /** 铺满父级宽度 */
  block?: boolean;
};

export function Button({ variant = 'secondary', block = false, type = 'button', className, ...rest }: ButtonProps) {
  return (
    <button type={type} className={clsx(styles.button, styles[variant], block && styles.block, className)} {...rest} />
  );
}
