import { useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from '@/components/button';
import { ErrorText } from '@/components/error-text';
import { EmptyState, Page } from '@/components/page';
import { TextField } from '@/components/text-field';
import { RequireUnlocked } from '@/features/session';
import { planListQuery, useCompletePlan, useCreatePlan, useDeletePlan } from '../queries';
import styles from './plan-page.module.css';

/**
 * 计划页。未解锁时只显示建库或解锁表单。
 *
 * @returns 计划页。
 */
export function PlanPage() {
  const { t } = useTranslation('plan');

  return (
    <Page title={t('title')}>
      <RequireUnlocked>
        <PlanBoard />
      </RequireUnlocked>
    </Page>
  );
}

/**
 * 已解锁后的列表：新建、完成、删除。标题去掉首尾空白后才能提交。
 *
 * @returns 计划列表。
 */
function PlanBoard() {
  const { t } = useTranslation('plan');
  const [title, setTitle] = useState('');
  const list = useQuery(planListQuery());
  const createPlan = useCreatePlan();
  const completePlan = useCompletePlan();
  const deletePlan = useDeletePlan();

  return (
    <>
      <form
        className={styles.toolbar}
        onSubmit={(event) => {
          event.preventDefault();
          const next = title.trim();
          if (!next) {
            return;
          }
          createPlan.mutate(
            { title: next, status: 'scheduled' },
            {
              onSuccess: () => setTitle('')
            }
          );
        }}
      >
        <TextField
          label={t('newTitle')}
          value={title}
          onChange={(event) => setTitle(event.target.value)}
          placeholder={t('newPlaceholder')}
        />
        <Button variant="primary" type="submit" disabled={createPlan.isPending || title.trim() === ''}>
          {t('create')}
        </Button>
      </form>
      {list.isPending ? <p className={styles.meta}>{t('loading')}</p> : null}
      {list.error ? <ErrorText error={list.error} /> : null}
      {createPlan.error ? <ErrorText error={createPlan.error} /> : null}
      {completePlan.error ? <ErrorText error={completePlan.error} /> : null}
      {deletePlan.error ? <ErrorText error={deletePlan.error} /> : null}
      {list.data && list.data.length === 0 ? <EmptyState>{t('empty')}</EmptyState> : null}
      {list.data && list.data.length > 0 ? (
        <ul className={styles.list}>
          {list.data.map((plan) => (
            <li key={plan.id} className={styles.item}>
              <div className={styles.title}>
                <div className={plan.status === 'done' ? styles.done : undefined}>{plan.title}</div>
                {plan.body ? <div className={styles.meta}>{plan.body}</div> : null}
              </div>
              <div className={styles.actions}>
                {plan.status !== 'done' ? (
                  <Button onClick={() => completePlan.mutate(plan.id)} disabled={completePlan.isPending}>
                    {t('complete')}
                  </Button>
                ) : null}
                <Button variant="danger" onClick={() => deletePlan.mutate(plan.id)} disabled={deletePlan.isPending}>
                  {t('delete')}
                </Button>
              </div>
            </li>
          ))}
        </ul>
      ) : null}
    </>
  );
}
