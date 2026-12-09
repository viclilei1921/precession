import { TitleBarAsideToggle } from './aside-toggle';
import { TitleBarHistory } from './history';
import styles from './index.module.css';

/** 侧栏开关和路由历史。档案锁定时仍然可用。 */
export function TitleBarNav() {
  return (
    <div className={styles.navButtons}>
      <TitleBarAsideToggle />
      <TitleBarHistory />
    </div>
  );
}
