'use client'

// Fork addition: the book's metadata, ComicInfo, which imports bring and exports carry.

import { create } from 'zustand'

import i18n from '@/lib/i18n'
import { send, useCommand } from '@/lib/queries'
import { useKoharuStore } from '@/lib/store'
import { commands, type ComicInfo, type Imported } from '@koharu/ipc/protocol'
import { toast } from '@koharu/ui/components/toast'

/** Whether `comic` holds anything: one whose fields were all emptied is of no use, as the backend
 * takes it. */
export function hasMetadata(comic: ComicInfo | null | undefined): boolean {
  return Boolean(comic) && Object.values(comic ?? {}).some((value) => value != null)
}

/** Metadata an import found when the project had its own, which the user keeps or takes. */
export const useFoundMetadata = create<{
  found: ComicInfo | null
  ask: (found: ComicInfo) => void
  close: () => void
}>()((set) => ({
  found: null,
  ask: (found) => set({ found }),
  close: () => set({ found: null }),
}))

/** Metadata the agent's model read from a file in another format, shown in the Metadata tab for
 * the user to check and change before applying it; nothing is applied until then. */
export const useMetadataDraft = create<{
  draft: ComicInfo | null
  review: (draft: ComicInfo) => void
  set: <Field extends keyof ComicInfo>(field: Field, value: ComicInfo[Field] | null) => void
  discard: () => void
}>()((set) => ({
  draft: null,
  review: (draft) => set({ draft }),
  set: (field, value) => set(({ draft }) => ({ draft: draft && { ...draft, [field]: value } })),
  discard: () => set({ draft: null }),
}))

/** Says what an import couldn't take of a ComicInfo.xml, asks about metadata it found that
 * differs from the project's, and shows a model's reading for review. */
export function reportImported(imported: Imported) {
  if (imported.unreadable !== null) {
    toast.add({
      type: 'error',
      title: i18n.t('metadata.unreadable'),
      description: imported.unreadable,
    })
  }
  if (imported.dropped.length > 0) {
    toast.add({
      type: 'info',
      title: i18n.t('metadata.dropped', { count: imported.dropped.length }),
      description: imported.dropped.join(', '),
    })
  }
  if (imported.comic !== null) useFoundMetadata.getState().ask(imported.comic)
  if (imported.draft !== null) {
    useMetadataDraft.getState().review(imported.draft)
    useKoharuStore.getState().showLeftPanel('metadata')
  }
}

/** Picks a file of the book's metadata: a ComicInfo.xml becomes it, and any other file the agent's
 * model reads, for review. Busy while the model reads. */
export function useImportMetadata() {
  const { run, busy } = useCommand(
    ['import-metadata'],
    async () => reportImported(await commands.importMetadata()),
    'metadata.reading',
  )
  return { importMetadata: () => run(), importingMetadata: busy }
}

/** Saves the book's metadata as a ComicInfo.xml. */
export function exportMetadata() {
  send(commands.exportMetadata)
}
