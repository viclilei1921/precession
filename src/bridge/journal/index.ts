import { call } from '../invoke';
import type { Journal, JournalInput, JournalLink, JournalLinkKind, JournalPatch, JournalQuery } from './type';

export type * from './type';

/**
 * 列出未删除的手记。不传条件时返回全部。
 *
 * @param [query] 类型、时间范围和高亮。省略时列出全部。
 * @returns 手记列表。每条不带流转。
 */
export function listJournals(query?: JournalQuery) {
  return call<Journal[]>('journal_list', { query: query ?? null });
}

/**
 * 读取一条手记，带流转。
 *
 * @param id 手记 id。
 * @returns 手记详情。
 */
export function getJournal(id: string) {
  return call<Journal>('journal_get', { id });
}

/**
 * 新建手记。标题去掉首尾空白后不能为空。
 *
 * @param input 手记内容。
 * @returns 新建后的手记。
 */
export function createJournal(input: JournalInput) {
  return call<Journal>('journal_create', { input });
}

/**
 * 更新手记。没传的字段保持原值。
 *
 * @param id 手记 id。
 * @param patch 要改的字段。
 * @returns 更新后的手记。
 */
export function updateJournal(id: string, patch: JournalPatch) {
  return call<Journal>('journal_update', { id, patch });
}

/**
 * 软删手记，并清掉流转和共用引用。
 *
 * @param id 手记 id。
 * @returns 删除完成。
 */
export function deleteJournal(id: string) {
  return call<void>('journal_delete', { id });
}

/**
 * 列出与手记相关的流转。
 *
 * @param journalId 手记 id。
 * @returns 流转列表。
 */
export function listJournalLinks(journalId: string) {
  return call<JournalLink[]>('journal_link_list', { journalId });
}

/**
 * 建立手记流转。两端类型必须和流转种类对得上。
 *
 * @param fromId 来源手记。
 * @param toId 目标手记。
 * @param kind 流转种类。
 * @returns 新建后的流转。
 */
export function createJournalLink(fromId: string, toId: string, kind: JournalLinkKind) {
  return call<JournalLink>('journal_link_create', { fromId, toId, kind });
}

/**
 * 删一条流转。
 *
 * @param id 流转 id。
 * @returns 删除完成。
 */
export function deleteJournalLink(id: string) {
  return call<void>('journal_link_delete', { id });
}
