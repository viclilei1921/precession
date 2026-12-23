import type { AnyRootRoute } from '@tanstack/react-router';
import { createRoute } from '@tanstack/react-router';
import { HomePage } from './pages/home-page';

export function createHomeRoute<TParent extends AnyRootRoute>(parentRoute: TParent) {
  return createRoute({
    getParentRoute: () => parentRoute,
    path: '/',
    component: HomePage
  });
}
