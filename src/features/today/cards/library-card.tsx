import { BookOpenIcon } from '@phosphor-icons/react';
import { useQuery } from '@tanstack/react-query';
import { useNavigate } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';
import { displayTitle } from '@/features/library/book';
import { useCardLayout } from '@/features/today/board/board';
import { bookListQuery } from '@/query/library/query';
import { PATH } from '@/router/path';
import { errorMessage } from '@/utils/error';
import styles from './tile.module.css';
import { TileHead } from './tile-head';

export function LibraryCard() {
  const { t } = useTranslation('today');
  const navigate = useNavigate();
  const booksQuery = useQuery(bookListQuery);
  const reading = [...(booksQuery.data ?? [])]
    .filter((book) => book.status === 'reading')
    .sort((left, right) => right.updatedAt - left.updatedAt)[0];
  const percent = reading ? Math.round(reading.progress * 100) : 0;
  const error = booksQuery.error;

  useCardLayout('library', `${booksQuery.isPending}:${reading?.id ?? ''}:${percent}`);

  return (
    <button type="button" className={styles.card} onClick={() => void navigate({ to: PATH.library })}>
      <TileHead tone="library" icon={BookOpenIcon} title={t('card.library')} />
      {error ? <p className={styles.error}>{errorMessage(error)}</p> : null}
      {reading ? (
        <>
          <p className={styles.lead}>{t('libraryCard.reading', { title: displayTitle(reading.title) })}</p>
          <div className={styles.bar} role="img" aria-label={t('libraryCard.progress', { percent })}>
            <span data-tone="library" style={{ width: `${percent}%` }} />
          </div>
        </>
      ) : (
        <p className={styles.note}>{booksQuery.isPending ? t('common.loading') : t('libraryCard.noBooks')}</p>
      )}
    </button>
  );
}
