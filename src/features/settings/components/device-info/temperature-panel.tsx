import { useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';
import type { TemperatureInfo } from '@/bridge';
import { temperatureInfoQuery } from '../../queries';
import { textOrEmpty } from './format';
import styles from './index.module.css';
import { InfoRows } from './info-rows';
import { QueryStatus } from './query-status';
import type { InfoRow, Translate } from './types';

export function TemperaturePanel() {
  const { t } = useTranslation('settings');
  const query = useQuery(temperatureInfoQuery);
  const empty = t('device.empty');

  return (
    <>
      <QueryStatus pending={query.isPending} error={query.error} />
      {query.data && query.data.length === 0 ? (
        <p className={styles.status}>{t('device.temperature.unavailable')}</p>
      ) : null}
      {query.data && query.data.length > 0 ? <InfoRows rows={temperatureRows(query.data, t, empty)} /> : null}
    </>
  );
}

function temperatureRows(temperatures: TemperatureInfo[], t: Translate, empty: string): InfoRow[] {
  return temperatures.flatMap((sensor) => {
    const prefix = textOrEmpty(sensor.label, t('device.temperature.sensor'));
    const items = [
      { label: `${prefix} ${t('device.temperature.current')}`, value: formatCelsius(sensor.temperature, empty) }
    ];

    if (sensor.max !== null) {
      items.push({ label: `${prefix} ${t('device.temperature.max')}`, value: formatCelsius(sensor.max, empty) });
    }
    if (sensor.critical !== null) {
      items.push({
        label: `${prefix} ${t('device.temperature.critical')}`,
        value: formatCelsius(sensor.critical, empty)
      });
    }

    return items;
  });
}

function formatCelsius(value: number | null | undefined, empty: string) {
  if (value === undefined || value === null || !Number.isFinite(value)) {
    return empty;
  }

  return `${value.toFixed(1)} °C`;
}
