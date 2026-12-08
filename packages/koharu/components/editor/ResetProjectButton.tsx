'use client'

// Fork addition: upstream starts a project over only by deleting its pages and clearing its
// metadata apart.

import { useMutation } from '@tanstack/react-query'
import { ListRestart } from 'lucide-react'
import { useState } from 'react'
import { useTranslation } from 'react-i18next'

import { hasMetadata, useMetadataDraft } from '@/lib/metadata'
import { useProject } from '@/lib/queries'
import { resetProject } from '@/lib/scene'
import { useKoharuStore } from '@/lib/store'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@koharu/ui/components/alert-dialog'
import { Button } from '@koharu/ui/components/button'
import { Tooltip, TooltipContent, TooltipTrigger } from '@koharu/ui/components/tooltip'

/** Deletes every page and the book's metadata, after asking, as one undo step. */
export function ResetProjectButton() {
  const { t } = useTranslation()
  const project = useProject().data
  const pages = project?.pages ?? []
  const comic = hasMetadata(project?.meta.comic)
  const running = useKoharuStore((state) =>
    Object.values(state.jobs).some((job) => job.state === 'running'),
  )
  const [open, setOpen] = useState(false)
  const reset = useMutation({
    mutationFn: () => resetProject(pages.map((page) => page.id)),
    onSuccess: () => {
      const store = useKoharuStore.getState()
      store.selectPages([])
      store.selectLayers([])
      useMetadataDraft.getState().discard()
    },
  })
  const label = t('navigator.resetProject')

  return (
    <>
      <Tooltip>
        <TooltipTrigger
          render={
            <Button
              variant='ghost'
              size='icon-xs'
              disabled={running || reset.isPending || (pages.length === 0 && !comic)}
              aria-label={label}
              className='shrink-0 shadow-none hover:text-destructive'
              onClick={() => setOpen(true)}
            />
          }
        >
          <ListRestart />
        </TooltipTrigger>
        <TooltipContent side='bottom'>{label}</TooltipContent>
      </Tooltip>
      <AlertDialog open={open} onOpenChange={setOpen}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>{t('navigator.resetProjectTitle')}</AlertDialogTitle>
            <AlertDialogDescription>
              {t('navigator.resetProjectDescription', { count: pages.length })}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
            <AlertDialogAction
              variant='destructive'
              onClick={() => {
                setOpen(false)
                reset.mutate()
              }}
            >
              {t('navigator.resetProjectAction')}
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </>
  )
}
