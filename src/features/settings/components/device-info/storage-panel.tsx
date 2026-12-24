import { useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';
import type { DiskInfo } from '@/bridge';
import { diskInfoQuery } from '../../queries';
import { formatBytes, textOrEmpty } from './format';
import { InfoRows } from './info-rows';
import { QueryStatus } from './query-status';
import type { InfoRow, Translate } from './types';

export function StoragePanel() {
  const { t } = useTranslation('settings');
  const query = useQuery(diskInfoQuery);
  const empty = t('device.empty');

  return (
    <>
      <QueryStatus pending={query.isPending} error={query.error} />
      {query.data ? <InfoRows rows={storageRows(query.data, t, empty)} /> : null}
    </>
  );
}

function storageRows(disks: DiskInfo[], t: Translate, empty: string): InfoRow[] {
  const rows = disks.flatMap((disk) => {
    const mount = textOrEmpty(disk.mountPoint, t('device.storage.mount'));

    return [
      { label: `${mount} ${t('device.storage.name')}`, value: textOrEmpty(disk.name, empty) },
      { label: `${mount} ${t('device.storage.fileSystem')}`, value: textOrEmpty(disk.fileSystem, empty) },
      { label: `${mount} ${t('device.storage.total')}`, value: formatBytes(disk.totalSpace, empty) },
      { label: `${mount} ${t('device.storage.free')}`, value: formatBytes(disk.availableSpace, empty) },
      { label: `${mount} ${t('device.storage.type')}`, value: diskKindLabel(disk.kind, t, empty) }
    ];
  });

  if (rows.length === 0) {
    return [
      { label: t('device.storage.total'), value: empty },
      { label: t('device.storage.free'), value: empty },
      { label: t('device.storage.type'), value: empty }
    ];
  }

  return rows;
}

function diskKindLabel(kind: string, t: Translate, empty: string) {
  if (kind === 'HDD' || kind === 'SSD') {
    return t(`device.storage.kinds.${kind}`);
  }

  return empty;
}
