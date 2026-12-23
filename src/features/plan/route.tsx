import type { AnyRootRoute } from '@tanstack/react-router';
import { createRoute } from '@tanstack/react-router';
import { PlanPage } from './pages/plan-page';

export function createPlanRoute<TParent extends AnyRootRoute>(parentRoute: TParent) {
  return createRoute({
    getParentRoute: () => parentRoute,
    path: '/plan',
    component: PlanPage
  });
}
