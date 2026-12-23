import { Outlet } from '@tanstack/react-router';
import styles from './index.module.css';
import Sidebar from './sidebar';

export default function Layout() {
  return (
    <div className={styles.app}>
      <Sidebar />
      <Outlet />
    </div>
  );
}
