import { Outlet } from '@tanstack/react-router';
import styles from './index.module.css';
import Sidebar from './sidebar';
import Titlebar from './titlebar';

export default function Layout() {
  return (
    <div className={styles.app}>
      <Titlebar />
      <Sidebar />
      <Outlet />
    </div>
  );
}
