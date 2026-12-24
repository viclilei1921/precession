import { useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';
import type { NetworkInfo } from '@/bridge';
import { networkInfoQuery } from '../../queries';
import { formatBytes, formatCount, textOrEmpty } from './format';
import { InfoRows } from './info-rows';
import { QueryStatus } from './query-status';
import type { InfoRow, Translate } from './types';

const NETWORK_STATES = [
  'up',
  'down',
  'testing',
  'unknown',
  'dormant',
  'notpresent',
  'lowerlayerdown',
  'other'
] as const;

type NetworkState = (typeof NETWORK_STATES)[number];

export function NetworkPanel() {
  const { t } = useTranslation('settings');
  const query = useQuery(networkInfoQuery);
  const empty = t('device.empty');

  return (
    <>
      <QueryStatus pending={query.isPending} error={query.error} />
      {query.data ? <InfoRows rows={networkRows(query.data, t, empty)} /> : null}
    </>
  );
}

function networkRows(networks: NetworkInfo[], t: Translate, empty: string): InfoRow[] {
  const rows = networks.flatMap((network) => {
    const prefix = textOrEmpty(network.name, t('device.network.interface'));

    return [
      { label: `${prefix} ${t('device.network.mac')}`, value: textOrEmpty(network.mac, empty) },
      { label: `${prefix} ${t('device.network.ip')}`, value: network.ips.length > 0 ? network.ips.join(', ') : empty },
      { label: `${prefix} ${t('device.network.state')}`, value: networkStateLabel(network.state, t, empty) },
      {
        label: `${prefix} ${t('device.network.transmitSpeed')}`,
        value: formatBitRate(network.transmitSpeed, empty)
      },
      {
        label: `${prefix} ${t('device.network.receiveSpeed')}`,
        value: formatBitRate(network.receiveSpeed, empty)
      },
      { label: `${prefix} ${t('device.network.received')}`, value: formatBytes(network.received, empty) },
      { label: `${prefix} ${t('device.network.transmitted')}`, value: formatBytes(network.transmitted, empty) },
      { label: `${prefix} ${t('device.network.packetsReceived')}`, value: formatCount(network.packetsReceived) },
      {
        label: `${prefix} ${t('device.network.packetsTransmitted')}`,
        value: formatCount(network.packetsTransmitted)
      },
      { label: `${prefix} ${t('device.network.errorsReceived')}`, value: formatCount(network.errorsReceived) },
      { label: `${prefix} ${t('device.network.errorsTransmitted')}`, value: formatCount(network.errorsTransmitted) }
    ];
  });

  if (rows.length === 0) {
    return [{ label: t('device.network.mac'), value: empty }];
  }

  return rows;
}

function networkStateLabel(value: string, t: Translate, empty: string) {
  if (isNetworkState(value)) {
    return t(`device.network.states.${value}`);
  }

  return textOrEmpty(value, empty);
}

function isNetworkState(value: string): value is NetworkState {
  return NETWORK_STATES.some((state) => state === value);
}

function formatBitRate(bps: number | null | undefined, empty: string) {
  if (bps === undefined || bps === null || bps <= 0) {
    return empty;
  }

  const units = ['bps', 'Kbps', 'Mbps', 'Gbps'] as const;
  let size = bps;
  let unit = 0;

  while (size >= 1000 && unit < units.length - 1) {
    size /= 1000;
    unit += 1;
  }

  const digits = unit === 0 ? 0 : 1;
  return `${size.toFixed(digits)} ${units[unit]}`;
}
