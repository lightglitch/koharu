'use client'

// Fork addition: the book's metadata, ComicInfo, which imports bring and exports carry.

import { create } from 'zustand'

import i18n from '@/lib/i18n'
import { send } from '@/lib/queries'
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

/** Says what an import couldn't take of a ComicInfo.xml, and asks about metadata it found that
 * differs from the project's. */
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
}

/** Picks a ComicInfo.xml and makes it the book's metadata. */
export function importMetadata() {
  send(async () => reportImported(await commands.importMetadata()))
}

/** Saves the book's metadata as a ComicInfo.xml. */
export function exportMetadata() {
  send(commands.exportMetadata)
}
