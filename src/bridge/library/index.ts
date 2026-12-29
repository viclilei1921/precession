import { call } from '../invoke';
import type { Book, BookInput, BookNote, BookNoteInput, BookNotePatch, BookPatch, BookQuery } from './type';

export type * from './type';

/**
 * 列出明文库中未删除的书籍。不传条件时返回全部。
 *
 * @param [query] 阅读状态。省略时列出全部。
 * @returns 书籍列表。每条带附件。
 */
export function listBooks(query?: BookQuery) {
  return call<Book[]>('book_list', { query: query ?? null });
}

/**
 * 读取明文库中的一条书籍，带附件。
 *
 * @param id 书籍 id。
 * @returns 书籍详情。
 */
export function getBook(id: string) {
  return call<Book>('book_get', { id });
}

/**
 * 在明文库新建书籍。书名去掉首尾空白后不能为空。
 *
 * @param input 书籍内容。
 * @returns 新建后的书籍。
 */
export function createBook(input: BookInput) {
  return call<Book>('book_create', { input });
}

/**
 * 更新明文库中的书籍。没传的字段保持原值。
 *
 * @param id 书籍 id。
 * @param patch 要改的字段。
 * @returns 更新后的书籍。
 */
export function updateBook(id: string, patch: BookPatch) {
  return call<Book>('book_update', { id, patch });
}

/**
 * 软删明文库中的书籍，并清掉该书的书摘和附件元数据。
 *
 * @param id 书籍 id。
 * @returns 删除完成。
 */
export function deleteBook(id: string) {
  return call<void>('book_delete', { id });
}

/**
 * 列出明文库中一本书上未删除的书摘和笔记。
 *
 * @param bookId 书籍 id。
 * @returns 笔记列表。
 */
export function listBookNotes(bookId: string) {
  return call<BookNote[]>('book_note_list', { bookId });
}

/**
 * 读取明文库中的一条书摘或笔记。
 *
 * @param id 笔记 id。
 * @returns 笔记详情。
 */
export function getBookNote(id: string) {
  return call<BookNote>('book_note_get', { id });
}

/**
 * 在明文库新建书摘或笔记。所属书籍必须仍存在。
 *
 * @param input 笔记内容。
 * @returns 新建后的笔记。
 */
export function createBookNote(input: BookNoteInput) {
  return call<BookNote>('book_note_create', { input });
}

/**
 * 更新明文库中的书摘或笔记。没传的字段保持原值。
 *
 * @param id 笔记 id。
 * @param patch 要改的字段。
 * @returns 更新后的笔记。
 */
export function updateBookNote(id: string, patch: BookNotePatch) {
  return call<BookNote>('book_note_update', { id, patch });
}

/**
 * 软删明文库中的书摘或笔记，并清掉附件元数据。
 *
 * @param id 笔记 id。
 * @returns 删除完成。
 */
export function deleteBookNote(id: string) {
  return call<void>('book_note_delete', { id });
}

/**
 * 列出加密库中未删除的书籍。不传条件时返回全部。需要先解锁。
 *
 * @param [query] 阅读状态。省略时列出全部。
 * @returns 书籍列表。每条带附件。
 */
export function listVaultBooks(query?: BookQuery) {
  return call<Book[]>('vault_book_list', { query: query ?? null });
}

/**
 * 读取加密库中的一条书籍，带附件。需要先解锁。
 *
 * @param id 书籍 id。
 * @returns 书籍详情。
 */
export function getVaultBook(id: string) {
  return call<Book>('vault_book_get', { id });
}

/**
 * 在加密库新建书籍。书名去掉首尾空白后不能为空。需要先解锁。
 *
 * @param input 书籍内容。
 * @returns 新建后的书籍。
 */
export function createVaultBook(input: BookInput) {
  return call<Book>('vault_book_create', { input });
}

/**
 * 更新加密库中的书籍。没传的字段保持原值。需要先解锁。
 *
 * @param id 书籍 id。
 * @param patch 要改的字段。
 * @returns 更新后的书籍。
 */
export function updateVaultBook(id: string, patch: BookPatch) {
  return call<Book>('vault_book_update', { id, patch });
}

/**
 * 软删加密库中的书籍，并清掉该书的书摘和附件元数据。需要先解锁。
 *
 * @param id 书籍 id。
 * @returns 删除完成。
 */
export function deleteVaultBook(id: string) {
  return call<void>('vault_book_delete', { id });
}

/**
 * 列出加密库中一本书上未删除的书摘和笔记。需要先解锁。
 *
 * @param bookId 书籍 id。
 * @returns 笔记列表。
 */
export function listVaultBookNotes(bookId: string) {
  return call<BookNote[]>('vault_book_note_list', { bookId });
}

/**
 * 读取加密库中的一条书摘或笔记。需要先解锁。
 *
 * @param id 笔记 id。
 * @returns 笔记详情。
 */
export function getVaultBookNote(id: string) {
  return call<BookNote>('vault_book_note_get', { id });
}

/**
 * 在加密库新建书摘或笔记。所属书籍必须仍存在。需要先解锁。
 *
 * @param input 笔记内容。
 * @returns 新建后的笔记。
 */
export function createVaultBookNote(input: BookNoteInput) {
  return call<BookNote>('vault_book_note_create', { input });
}

/**
 * 更新加密库中的书摘或笔记。没传的字段保持原值。需要先解锁。
 *
 * @param id 笔记 id。
 * @param patch 要改的字段。
 * @returns 更新后的笔记。
 */
export function updateVaultBookNote(id: string, patch: BookNotePatch) {
  return call<BookNote>('vault_book_note_update', { id, patch });
}

/**
 * 软删加密库中的书摘或笔记，并清掉附件元数据。需要先解锁。
 *
 * @param id 笔记 id。
 * @returns 删除完成。
 */
export function deleteVaultBookNote(id: string) {
  return call<void>('vault_book_note_delete', { id });
}
