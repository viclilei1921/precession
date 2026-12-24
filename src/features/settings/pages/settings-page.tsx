import { useTranslation } from 'react-i18next';
import { logError } from '@/bridge';
import { Page } from '@/components/page';
import { setLanguage } from '@/i18n';
import type { LanguagePreference, ThemePreference } from '@/settings';
import { LANGUAGE_PREFERENCES, setTheme, THEME_PREFERENCES, useSettings } from '@/settings';
import { DeviceInfo } from '../components/device-info';
import { OptionGroup } from '../components/option-group';
import styles from './settings-page.module.css';

export function SettingsPage() {
  const { t } = useTranslation('settings');
  const settings = useSettings();

  const languageOptions = LANGUAGE_PREFERENCES.map((value) => ({ value, label: t(`language.${value}`) }));
  const themeOptions = THEME_PREFERENCES.map((value) => ({ value, label: t(`theme.${value}`) }));

  return (
    <Page title={t('title')}>
      <div className={styles.list}>
        <OptionGroup<LanguagePreference>
          label={t('language.label')}
          name="language"
          value={settings.language}
          options={languageOptions}
          onChange={(next) => setLanguage(next).catch(logError)}
        />
        <OptionGroup<ThemePreference>
          label={t('theme.label')}
          name="theme"
          value={settings.theme}
          options={themeOptions}
          onChange={(next) => setTheme(next).catch(logError)}
        />
        <DeviceInfo />
      </div>
    </Page>
  );
}
