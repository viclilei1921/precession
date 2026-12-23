import type { AnyRootRoute } from '@tanstack/react-router';
import { createRoute } from '@tanstack/react-router';
import { SettingsPage } from './pages/settings-page';

export function createSettingsRoute<TParent extends AnyRootRoute>(parentRoute: TParent) {
  return createRoute({
    getParentRoute: () => parentRoute,
    path: '/settings',
    component: SettingsPage
  });
}
