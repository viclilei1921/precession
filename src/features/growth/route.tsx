import type { AnyRootRoute } from '@tanstack/react-router';
import { createRoute } from '@tanstack/react-router';
import { GrowthPage } from './pages/growth-page';

export function createGrowthRoute<TParent extends AnyRootRoute>(parentRoute: TParent) {
  return createRoute({
    getParentRoute: () => parentRoute,
    path: '/growth',
    component: GrowthPage
  });
}
