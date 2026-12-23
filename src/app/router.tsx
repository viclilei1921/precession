import type { QueryClient } from '@tanstack/react-query';
import { createRootRouteWithContext, createRouter } from '@tanstack/react-router';
import { createGrowthRoute } from '@/features/growth';
import { createHomeRoute } from '@/features/home';
import { createJournalRoute } from '@/features/journal';
import { createLibraryRoute } from '@/features/library';
import { createPlanRoute } from '@/features/plan';
import { createSettingsRoute } from '@/features/settings';
import Layout from '@/layout';
import { queryClient } from './query-client';

const rootRoute = createRootRouteWithContext<{ queryClient: QueryClient }>()();

rootRoute.update({ component: Layout });

export const router = createRouter({
  routeTree: rootRoute.addChildren([
    createHomeRoute(rootRoute),
    createPlanRoute(rootRoute),
    createJournalRoute(rootRoute),
    createGrowthRoute(rootRoute),
    createLibraryRoute(rootRoute),
    createSettingsRoute(rootRoute)
  ]),
  context: { queryClient }
});
