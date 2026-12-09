import { createHashHistory, createRootRoute, createRoute, createRouter, redirect } from '@tanstack/react-router';
import { CipherPage } from '@/features/cipher/page';
import { FilesPage } from '@/features/files/page';
import { GrowthEntryPage } from '@/features/growth/entry-page';
import { GrowthRoute } from '@/features/growth/route';
import { ImagePage } from '@/features/image/page';
import { JournalEntryPage } from '@/features/journal/entry-page';
import { JournalPage } from '@/features/journal/page';
import { LibraryPage } from '@/features/library/page';
import { ReadPage } from '@/features/library/read-page';
import { ReaderPage } from '@/features/library/reader-page';
import { PlanRoute } from '@/features/plan/route';
import { SettingsRoute } from '@/features/settings/route';
import { TodayPage } from '@/features/today/page';
import { VideoPage } from '@/features/video/page';
import { ViewerPage } from '@/features/viewer/page';
import { ContentLayout } from '@/layout/content';
import { VaultGate } from '@/layout/lock';
import { useAppStore } from '@/store/app';
import { PATH } from './path';

const rootRoute = createRootRoute({
  component: ContentLayout
});

const indexRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: PATH.root,
  beforeLoad: () => {
    throw redirect({ to: useAppStore.getState().isMobile() ? PATH.plan : PATH.today });
  }
});

function TodayGate() {
  return (
    <VaultGate>
      <TodayPage />
    </VaultGate>
  );
}

const todayRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: PATH.today,
  component: TodayGate
});

type PlanSearch = {
  create?: boolean;
  id?: string;
};

function validatePlanSearch(search: Record<string, unknown>): PlanSearch {
  const next: PlanSearch = {};
  if (search.create === true || search.create === '1' || search.create === 'true') {
    next.create = true;
  }
  if (typeof search.id === 'string' && search.id.length > 0) {
    next.id = search.id;
  }
  return next;
}

function PlanGate() {
  return (
    <VaultGate>
      <PlanRoute />
    </VaultGate>
  );
}

const planRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: PATH.plan,
  validateSearch: validatePlanSearch,
  component: PlanGate
});

type JournalSearch = {
  create?: boolean;
  kind?: 'diary' | 'spark' | 'writing';
};

function validateJournalSearch(search: Record<string, unknown>): JournalSearch {
  const next: JournalSearch = {};
  if (search.create === true || search.create === '1' || search.create === 'true') {
    next.create = true;
  }
  if (search.kind === 'diary' || search.kind === 'spark' || search.kind === 'writing') {
    next.kind = search.kind;
  }
  return next;
}

function JournalGate() {
  return (
    <VaultGate>
      <JournalPage />
    </VaultGate>
  );
}

const journalRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: PATH.journal,
  validateSearch: validateJournalSearch,
  component: JournalGate
});

function JournalEntryGate() {
  return (
    <VaultGate>
      <JournalEntryPage />
    </VaultGate>
  );
}

const journalEntryRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: PATH.journalEntry,
  component: JournalEntryGate
});

type GrowthSearch = {
  create?: boolean;
  kind?: 'milestone' | 'moment';
  id?: string;
  member?: string;
  sheet?: 'family' | 'measure';
  /** `new` 是添加家人，其他值是正在编辑的家人 */
  edit?: string;
};

function validateGrowthSearch(search: Record<string, unknown>): GrowthSearch {
  const next: GrowthSearch = {};
  if (search.create === true || search.create === '1' || search.create === 'true') {
    next.create = true;
  }
  if (search.kind === 'milestone' || search.kind === 'moment') {
    next.kind = search.kind;
  }
  if (typeof search.id === 'string' && search.id.length > 0) {
    next.id = search.id;
  }
  if (typeof search.member === 'string' && search.member.length > 0) {
    next.member = search.member;
  }
  if (search.sheet === 'family' || search.sheet === 'measure') {
    next.sheet = search.sheet;
  }
  if (search.edit === 'new' || (typeof search.edit === 'string' && search.edit.length > 0)) {
    next.edit = search.edit;
  }
  return next;
}

function GrowthGate() {
  return (
    <VaultGate>
      <GrowthRoute />
    </VaultGate>
  );
}

const growthRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: PATH.growth,
  validateSearch: validateGrowthSearch,
  component: GrowthGate
});

function GrowthEntryGate() {
  return (
    <VaultGate>
      <GrowthEntryPage />
    </VaultGate>
  );
}

const growthEntryRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: PATH.growthEntry,
  component: GrowthEntryGate
});

type LibrarySearch = {
  create?: boolean;
};

function validateLibrarySearch(search: Record<string, unknown>): LibrarySearch {
  if (search.create === true || search.create === '1' || search.create === 'true') {
    return { create: true };
  }
  return {};
}

const libraryRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: PATH.library,
  validateSearch: validateLibrarySearch,
  component: LibraryPage
});

type BookSearch = {
  task?: string;
  note?: string;
};

function validateBookSearch(search: Record<string, unknown>): BookSearch {
  const next: BookSearch = {};
  if (typeof search.task === 'string' && search.task.length > 0) {
    next.task = search.task;
  }
  if (typeof search.note === 'string' && search.note.length > 0) {
    next.note = search.note;
  }
  return next;
}

const readerRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: PATH.bookReader,
  validateSearch: validateBookSearch,
  component: ReaderPage
});

const readRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: PATH.bookRead,
  component: ReadPage
});

const videoRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: PATH.video,
  component: VideoPage
});

const imageRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: PATH.image,
  component: ImagePage
});

const cipherRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: PATH.cipher,
  component: CipherPage
});

const toolboxRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: PATH.toolbox,
  beforeLoad: () => {
    throw redirect({ to: PATH.video });
  }
});

const toolboxFileRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: PATH.toolboxFile,
  beforeLoad: () => {
    throw redirect({ to: PATH.cipher });
  }
});

const toolboxImageRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: PATH.toolboxImage,
  beforeLoad: () => {
    throw redirect({ to: PATH.image });
  }
});

const toolboxVideoRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: PATH.toolboxVideo,
  beforeLoad: () => {
    throw redirect({ to: PATH.video });
  }
});

const filesRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: PATH.files,
  component: FilesPage
});

const viewerRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: PATH.viewer,
  component: ViewerPage
});

const SETTINGS_SHEETS = ['theme', 'language', 'reading', 'versions', 'archive', 'lockconfirm'] as const;

type SettingsSearch = {
  sheet?: (typeof SETTINGS_SHEETS)[number];
};

function validateSettingsSearch(search: Record<string, unknown>): SettingsSearch {
  const sheet = search.sheet;
  if (typeof sheet === 'string' && (SETTINGS_SHEETS as readonly string[]).includes(sheet)) {
    return { sheet: sheet as SettingsSearch['sheet'] };
  }
  return {};
}

const settingsRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: PATH.settings,
  validateSearch: validateSettingsSearch,
  component: SettingsRoute
});

const routeTree = rootRoute.addChildren([
  indexRoute,
  todayRoute,
  planRoute,
  journalRoute,
  journalEntryRoute,
  growthRoute,
  growthEntryRoute,
  libraryRoute,
  readerRoute,
  readRoute,
  videoRoute,
  imageRoute,
  cipherRoute,
  toolboxRoute,
  toolboxFileRoute,
  toolboxImageRoute,
  toolboxVideoRoute,
  filesRoute,
  viewerRoute,
  settingsRoute
]);

export const router = createRouter({
  routeTree,
  history: createHashHistory()
});

declare module '@tanstack/react-router' {
  interface Register {
    router: typeof router;
  }
}
