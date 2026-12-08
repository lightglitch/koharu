'use client'

// Fork addition: upstream's left pane is the page rail alone.

import { Files, Tags } from 'lucide-react'
import { useEffect } from 'react'
import { useTranslation } from 'react-i18next'

import { FoundMetadataDialog, MetadataPanel } from '@/components/editor/MetadataPanel'
import { PageRail } from '@/components/editor/PageRail'
import { ResetProjectButton } from '@/components/editor/ResetProjectButton'
import { useMetadataDraft } from '@/lib/metadata'
import { useProject } from '@/lib/queries'
import { useKoharuStore, type LeftPanel } from '@/lib/store'
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@koharu/ui/components/tabs'

/** The left pane: the pages and the book's metadata as tabs, as the right pane holds its panels.
 * The page count sits on the Pages tab, so it shows from either. */
export function LeftSidebar() {
  const { t } = useTranslation()
  const leftPanel = useKoharuStore((state) => state.leftPanel)
  const showLeftPanel = useKoharuStore((state) => state.showLeftPanel)
  const count = useProject().data?.pages.length ?? 0
  // A model's reading under review belongs to the open project; it goes as the project closes.
  useEffect(() => () => useMetadataDraft.getState().discard(), [])
  // The right pane's tabs, shown in the accent colour, hovered or not, their underline too.
  const tab =
    'h-7 min-w-0 flex-none gap-1 px-1.5 text-[10px] font-semibold after:bg-primary data-active:text-primary data-active:hover:text-primary [&_svg]:size-3'
  return (
    <aside className='flex h-full min-h-0 flex-col bg-[var(--surface-sidebar)]'>
      <Tabs
        value={leftPanel}
        onValueChange={(next) => showLeftPanel(next as LeftPanel)}
        className='min-h-0 flex-1 gap-0'
      >
        <div className='flex h-10 shrink-0 items-center border-b border-border/80 pr-1.5'>
          <TabsList
            variant='line'
            className='h-full min-w-0 flex-1 justify-start overflow-hidden rounded-none px-1'
          >
            <TabsTrigger value='pages' className={tab}>
              <Files />
              {t('navigator.pages')}
              <span className='rounded-full bg-primary/[0.07] px-1.5 py-0.5 text-[9px] font-normal text-muted-foreground tabular-nums'>
                {count}
              </span>
            </TabsTrigger>
            <TabsTrigger value='metadata' className={tab}>
              <Tags />
              {t('metadata.title')}
            </TabsTrigger>
          </TabsList>
          <ResetProjectButton />
        </div>
        {/* Kept mounted, so the rail keeps its scroll and thumbnails across a look at Metadata. */}
        <TabsContent value='pages' keepMounted className='flex min-h-0 flex-col'>
          <PageRail />
        </TabsContent>
        <TabsContent value='metadata' className='flex min-h-0 flex-col'>
          <MetadataPanel />
        </TabsContent>
      </Tabs>
      <FoundMetadataDialog />
    </aside>
  )
}
