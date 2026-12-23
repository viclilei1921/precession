import type { AnyRootRoute } from '@tanstack/react-router';
import { createRoute } from '@tanstack/react-router';
import { JournalPage } from './pages/journal-page';

export function createJournalRoute<TParent extends AnyRootRoute>(parentRoute: TParent) {
  return createRoute({
    getParentRoute: () => parentRoute,
    path: '/journal',
    component: JournalPage
  });
}
