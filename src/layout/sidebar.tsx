import type { LinkProps } from '@tanstack/react-router';
import { Link } from '@tanstack/react-router';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { LockButton } from '@/features/session';
import styles from './sidebar.module.css';

function NavGroup({ title, children }: { title?: string; children: ReactNode }) {
  return (
    <section className={styles.group}>
      {title ? <h2 className={styles.groupTitle}>{title}</h2> : null}
      <ul className={styles.list}>{children}</ul>
    </section>
  );
}

function NavItem({ to, exact, children }: { to: LinkProps['to']; exact?: boolean; children: string }) {
  return (
    <li>
      <Link to={to} className={styles.link} activeProps={{ className: styles.active }} activeOptions={{ exact }}>
        {children}
      </Link>
    </li>
  );
}

export default function Sidebar() {
  const { t } = useTranslation();

  return (
    <aside className={styles.sidebar}>
      <div className={styles.brand}>{t('appName')}</div>
      <nav className={styles.nav}>
        <NavGroup>
          <NavItem to="/" exact>
            {t('nav.home')}
          </NavItem>
        </NavGroup>
        <NavGroup title={t('navGroup.record')}>
          <NavItem to="/plan">{t('nav.plan')}</NavItem>
          <NavItem to="/journal">{t('nav.journal')}</NavItem>
          <NavItem to="/growth">{t('nav.growth')}</NavItem>
          <NavItem to="/library">{t('nav.library')}</NavItem>
        </NavGroup>
        <NavGroup title={t('navGroup.system')}>
          <NavItem to="/settings">{t('nav.settings')}</NavItem>
        </NavGroup>
      </nav>
      <div className={styles.footer}>
        <LockButton />
      </div>
    </aside>
  );
}
