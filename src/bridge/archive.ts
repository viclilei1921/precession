import { open, save } from '@tauri-apps/plugin-dialog';
import i18n from '@/i18n';
import { invokeCommand } from './invoke';
import { needsMaterialize } from './files';

/** 当前档案的位置和上传文件用量 */
export type ArchiveInfo = {
  path: string;
  fileCount: number;
  fileBytes: number;
};

/** 导出完成的压缩包 */
export type ArchiveExport = {
  path: string;
  fileCount: number;
  bytes: number;
};

function archiveFilter() {
  return [{ name: i18n.t('files:dialog.archiveFilter'), extensions: ['zip'] }];
}

/** 当天的档案文件名，例如 precession-2026-10-31.zip */
export function todayArchiveName() {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, '0');
  const day = String(now.getDate()).padStart(2, '0');
  return `precession-${now.getFullYear()}-${month}-${day}.zip`;
}

/** 读取数据库路径，以及上传目录里正式文件的个数和字节数 */
export function archiveInfo() {
  return invokeCommand<ArchiveInfo>('archive_info');
}

export type ArchiveScope = 'vault' | 'all';

/** 把档案写到指定压缩包。vault 只含加密模块，all 连同书库。 */
export function archiveExport(path: string, scope: ArchiveScope) {
  return invokeCommand<ArchiveExport>('archive_export', { path, scope });
}

/** 用压缩包替换当前档案。成功后会话已关闭。 */
export function archiveImport(path: string, scope: ArchiveScope) {
  return invokeCommand<void>('archive_import', { path, scope });
}

/** 让用户选择压缩包的保存位置。取消时返回空字符串 */
export async function pickArchiveSave() {
  const selected = await save({
    defaultPath: todayArchiveName(),
    filters: archiveFilter()
  });
  return selected ?? '';
}

/** 让用户选择要导入的压缩包。取消时返回空字符串 */
export async function pickArchiveOpen() {
  const selected = await open({
    multiple: false,
    directory: false,
    fileAccessMode: 'scoped',
    filters: archiveFilter()
  });
  if (typeof selected !== 'string') {
    return '';
  }
  if (!needsMaterialize(selected)) {
    return selected;
  }
  const [path] = await invokeCommand<string[]>('materialize_picked', { paths: [selected] });
  return path ?? '';
}
