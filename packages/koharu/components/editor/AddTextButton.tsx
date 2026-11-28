'use client'

import { useMutation } from '@tanstack/react-query'
import { TextCursorInput } from 'lucide-react'
import { useTranslation } from 'react-i18next'

import { defaultStages, pipelineStages, useKoharuStore } from '@/lib/store'
import { commands, type Stage } from '@koharu/ipc/protocol'
import { Button } from '@koharu/ui/components/button'
import { Tooltip, TooltipContent, TooltipTrigger } from '@koharu/ui/components/tooltip'

// Fork addition: upstream's area bar only offers Generative Fill.

/** The stages a block can run after detection, and those it runs when the Run control has none
 * of them ticked: validation only when ticked. */
const AFTER_DETECTION: readonly Stage[] = pipelineStages.filter((stage) => stage !== 'detect')
const BY_DEFAULT: readonly Stage[] = defaultStages.filter((stage) => stage !== 'detect')

/** Makes the marked area a text block, for text detection missed, measures it as detection
 * measures the text it finds, its size, colours, outline, and font, and runs the Run control's
 * ticked stages after detection on that block alone: OCR, clean-up, and translation when none is
 * ticked. */
export function AddTextButton() {
  const { t } = useTranslation()
  const add = useMutation({
    mutationFn: async () => {
      const block = await commands.addTextFromArea()
      if (block === null) return
      const ticked = useKoharuStore.getState().processingStages
      const after = ticked.length
        ? AFTER_DETECTION.filter((stage) => ticked.includes(stage))
        : BY_DEFAULT
      await commands.runPipeline({ blocks: [block] }, ['detect', ...after])
    },
  })
  return (
    <Tooltip>
      <TooltipTrigger
        render={
          <Button
            type='button'
            size='sm'
            className='h-7 text-[11px]'
            disabled={add.isPending}
            onClick={() => add.mutate()}
          />
        }
      >
        <TextCursorInput />
        {t('area.addText')}
      </TooltipTrigger>
      <TooltipContent side='bottom'>{t('area.addTextHint')}</TooltipContent>
    </Tooltip>
  )
}
