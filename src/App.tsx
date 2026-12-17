import styles from './app.module.css';
import DbPanel from './features/db';

export default function App() {
  return (
    <div className={styles.app}>
      <h1>Welcome to Precession</h1>
      <DbPanel />
    </div>
  );
}
