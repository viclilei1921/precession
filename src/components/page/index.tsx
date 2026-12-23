import type { ReactNode } from 'react';
import styles from './index.module.css';

export type PageProps = {
  title: ReactNode;
  /** 标题右侧的操作 */
  actions?: ReactNode;
  children?: ReactNode;
};

/** 主区里一页的标准骨架：页头加可滚动的正文。 */
export function Page({ title, actions, children }: PageProps) {
  return (
    <section className={styles.page}>
      <header className={styles.header}>
        <h1 className={styles.title}>{title}</h1>
        {actions ? <div className={styles.actions}>{actions}</div> : null}
      </header>
      <div className={styles.body}>{children}</div>
    </section>
  );
}

/** 还没有内容时的占位。 */
export function EmptyState({ children }: { children: ReactNode }) {
  return <p className={styles.empty}>{children}</p>;
}
