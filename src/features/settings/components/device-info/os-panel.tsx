import { useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';
import type { OsInfo, Platform } from '@/bridge';
import { osInfoQuery } from '../../queries';
import { textOrEmpty } from './format';
import { InfoRows } from './info-rows';
import { QueryStatus } from './query-status';
import type { InfoRow, Translate } from './types';

const PLATFORMS: readonly Platform[] = [
  'linux',
  'macos',
  'ios',
  'freebsd',
  'dragonfly',
  'netbsd',
  'openbsd',
  'solaris',
  'android',
  'windows'
];

export function OsPanel() {
  const { t, i18n } = useTranslation('settings');
  const query = useQuery(osInfoQuery);
  const empty = t('device.empty');

  return (
    <>
      <QueryStatus pending={query.isPending} error={query.error} />
      {query.data ? <InfoRows rows={osRows(query.data, t, empty, i18n.language)} /> : null}
    </>
  );
}

function osRows(os: OsInfo, t: Translate, empty: string, language: string): InfoRow[] {
  return [
    { label: t('device.os.platform'), value: platformLabel(os.platform, t, empty) },
    { label: t('device.os.name'), value: textOrEmpty(os.name, empty) },
    { label: t('device.os.version'), value: textOrEmpty(os.version, empty) },
    { label: t('device.os.shortVersion'), value: textOrEmpty(os.shortVersion, empty) },
    { label: t('device.os.arch'), value: textOrEmpty(os.arch, empty) },
    { label: t('device.os.hostname'), value: textOrEmpty(os.hostname, empty) },
    { label: t('device.os.kernel'), value: textOrEmpty(os.kernel, empty) },
    { label: t('device.os.uptime'), value: formatUptime(os.uptime, t, empty) },
    { label: t('device.os.bootTime'), value: formatBootTime(os.bootTime, language, empty) }
  ];
}

function platformLabel(value: string, t: Translate, empty: string) {
  if (isPlatform(value)) {
    return t(`device.os.platforms.${value}`);
  }

  return textOrEmpty(value, empty);
}

function isPlatform(value: string): value is Platform {
  return PLATFORMS.some((platform) => platform === value);
}

function formatUptime(seconds: number | null, t: Translate, empty: string) {
  if (seconds === null || seconds < 0) {
    return empty;
  }

  const days = Math.floor(seconds / 86_400);
  const hours = Math.floor((seconds % 86_400) / 3_600);
  const minutes = Math.floor((seconds % 3_600) / 60);
  return t('device.os.uptimeValue', { days, hours, minutes });
}

function formatBootTime(bootTime: number | null, language: string, empty: string) {
  if (bootTime === null || bootTime <= 0) {
    return empty;
  }

  return new Date(bootTime * 1000).toLocaleString(language);
}
