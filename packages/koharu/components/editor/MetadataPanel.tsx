'use client'

// Fork addition: the book's metadata, ComicInfo, as a CBZ's ComicInfo.xml carries it.

import { ChevronRight, FileInput, FileOutput, LoaderCircle, Sparkles, Trash2 } from 'lucide-react'
import { useState, type KeyboardEvent } from 'react'
import { useTranslation } from 'react-i18next'

import { Choice } from '@/components/controls/Choice'
import {
  exportMetadata,
  hasMetadata,
  useFoundMetadata,
  useImportMetadata,
  useMetadataDraft,
} from '@/lib/metadata'
import { send, useProject } from '@/lib/queries'
import { clearComic, setComic, setComicField } from '@/lib/scene'
import { type ComicInfo, type Manga, type YesNo } from '@koharu/ipc/protocol'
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
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from '@koharu/ui/components/collapsible'
import { Input } from '@koharu/ui/components/input'
import { ScrollArea } from '@koharu/ui/components/scroll-area'
import { Textarea } from '@koharu/ui/components/textarea'
import { Tooltip, TooltipContent, TooltipTrigger } from '@koharu/ui/components/tooltip'

type Field = keyof ComicInfo

/** The form's sections, in ComicInfo's order within each; Book and Credits start open. */
const sections = [
  {
    id: 'book',
    open: true,
    fields: [
      'Series',
      'Title',
      'Number',
      'Volume',
      'Count',
      'LocalizedSeries',
      'SeriesSort',
      'AlternateSeries',
      'AlternateNumber',
      'AlternateCount',
      'Summary',
    ],
  },
  {
    id: 'credits',
    open: true,
    fields: [
      'Writer',
      'Penciller',
      'Inker',
      'Colorist',
      'Letterer',
      'CoverArtist',
      'Editor',
      'Translator',
    ],
  },
  {
    id: 'publication',
    open: false,
    fields: ['Publisher', 'Imprint', 'Year', 'Month', 'Day', 'Format', 'Web', 'GTIN'],
  },
  {
    id: 'classification',
    open: false,
    fields: [
      'Genre',
      'Tags',
      'LanguageISO',
      'Manga',
      'BlackAndWhite',
      'AgeRating',
      'CommunityRating',
    ],
  },
  {
    id: 'story',
    open: false,
    fields: [
      'Characters',
      'MainCharacterOrTeam',
      'Teams',
      'Locations',
      'StoryArc',
      'StoryArcNumber',
      'SeriesGroup',
    ],
  },
  { id: 'notes', open: false, fields: ['Notes', 'Review', 'ScanInformation'] },
] as const satisfies ReadonlyArray<{ id: string; open: boolean; fields: readonly Field[] }>

const long: ReadonlySet<Field> = new Set(['Summary', 'Notes', 'Review'])
const whole: ReadonlySet<Field> = new Set([
  'Count',
  'Volume',
  'AlternateCount',
  'Year',
  'Month',
  'Day',
])
/** Comma-separated in ComicInfo, which the field's placeholder says. */
const lists: ReadonlySet<Field> = new Set([
  'Writer',
  'Penciller',
  'Inker',
  'Colorist',
  'Letterer',
  'CoverArtist',
  'Editor',
  'Translator',
  'Genre',
  'Tags',
  'Characters',
  'Teams',
  'Locations',
  'StoryArc',
  'StoryArcNumber',
])

/** The value standing for an unset choice, which a select can't hold as null. */
const UNSET = '-'

const ageRatings = [
  'Unknown',
  'Adults Only 18+',
  'Early Childhood',
  'Everyone',
  'Everyone 10+',
  'G',
  'Kids to Adults',
  'M',
  'MA15+',
  'Mature 17+',
  'PG',
  'R18+',
  'Rating Pending',
  'Teen',
  'X18+',
] as const

/** The left pane's Metadata tab: the book's ComicInfo, each field saved as it's left. While a model's
 * reading of a file is under review, the fields show and change that draft, marking where it
 * differs from the book's, until it's applied or discarded. */
export function MetadataPanel() {
  const { t } = useTranslation()
  const comic = useProject().data?.meta.comic ?? null
  const filled = hasMetadata(comic)
  const [clearing, setClearing] = useState(false)
  const { importMetadata, importingMetadata } = useImportMetadata()
  const { draft, set: setDraft, discard } = useMetadataDraft()
  const shown = draft ?? comic

  return (
    <div className='flex min-h-0 flex-1 flex-col'>
      <header className='flex h-8 shrink-0 items-center justify-end gap-0.5 border-b border-border/80 px-2'>
        <ToolbarButton
          label={importingMetadata ? t('metadata.reading') : t('metadata.import')}
          disabled={importingMetadata || draft !== null}
          onClick={importMetadata}
        >
          {importingMetadata ? <LoaderCircle className='animate-spin' /> : <FileInput />}
        </ToolbarButton>
        <ToolbarButton
          label={t('metadata.export')}
          disabled={!filled || draft !== null}
          onClick={exportMetadata}
        >
          <FileOutput />
        </ToolbarButton>
        <ToolbarButton
          label={t('metadata.clear')}
          disabled={!filled || draft !== null}
          destructive
          onClick={() => setClearing(true)}
        >
          <Trash2 />
        </ToolbarButton>
      </header>
      {draft && (
        <div className='shrink-0 border-b border-border/80 bg-primary/[0.06] px-2.5 py-2'>
          <p className='flex gap-1.5 text-[10px] leading-4'>
            <Sparkles className='mt-0.5 size-3 shrink-0 text-primary' />
            {t('metadata.draft')}
          </p>
          <div className='mt-2 flex justify-end gap-1.5'>
            <Button size='xs' variant='outline' onClick={discard}>
              {t('metadata.discard')}
            </Button>
            <Button
              size='xs'
              onClick={() => {
                send(setComic, draft)
                discard()
              }}
            >
              {t('metadata.apply')}
            </Button>
          </div>
        </div>
      )}
      <ScrollArea className='min-h-0 flex-1' viewportClassName='px-2.5 py-2'>
        {!filled && !draft && (
          <p className='mb-2 text-[10px] leading-4 text-muted-foreground'>{t('metadata.empty')}</p>
        )}
        {sections.map((section) => (
          <Collapsible key={section.id} defaultOpen={section.open} className='mb-1'>
            <CollapsibleTrigger className='group flex w-full items-center gap-1 py-1 text-[11px] font-semibold'>
              <ChevronRight className='size-3 transition-transform group-data-[panel-open]:rotate-90' />
              {t(`metadata.section.${section.id}`)}
            </CollapsibleTrigger>
            <CollapsibleContent className='grid gap-2 pt-1 pb-2'>
              {section.fields.map((field) => {
                const saved = comic?.[field] ?? null
                return (
                  <MetadataField
                    key={field}
                    field={field}
                    value={shown?.[field] ?? null}
                    changed={draft !== null && (draft[field] ?? null) !== saved}
                    onSave={(next) =>
                      draft ? setDraft(field, next) : send(setComicField, field, next)
                    }
                  />
                )
              })}
            </CollapsibleContent>
          </Collapsible>
        ))}
      </ScrollArea>
      <AlertDialog open={clearing} onOpenChange={setClearing}>
        <AlertDialogContent size='sm'>
          <AlertDialogHeader>
            <AlertDialogTitle>{t('metadata.clearTitle')}</AlertDialogTitle>
            <AlertDialogDescription>{t('metadata.clearDescription')}</AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
            <AlertDialogAction
              variant='destructive'
              onClick={() => {
                setClearing(false)
                send(clearComic)
              }}
            >
              {t('metadata.clear')}
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </div>
  )
}

function ToolbarButton({
  label,
  disabled,
  destructive,
  onClick,
  children,
}: {
  label: string
  disabled?: boolean
  destructive?: boolean
  onClick: () => void
  children: React.ReactNode
}) {
  return (
    <Tooltip>
      <TooltipTrigger
        render={
          <Button
            variant='ghost'
            size='icon-xs'
            disabled={disabled}
            aria-label={label}
            className={destructive ? 'shadow-none hover:text-destructive' : 'shadow-none'}
            onClick={onClick}
          />
        }
      >
        {children}
      </TooltipTrigger>
      <TooltipContent side='bottom'>{label}</TooltipContent>
    </Tooltip>
  )
}

/** One field, its label above it, as the pane is narrow. A text saves when it's left or Enter is
 * pressed, a choice when it's chosen; an empty one unsets the field. `changed` marks a draft's
 * value that differs from the book's. */
function MetadataField({
  field,
  value,
  changed,
  onSave,
}: {
  field: Field
  value: ComicInfo[Field] | null
  changed: boolean
  onSave: (next: ComicInfo[Field] | null) => void
}) {
  const { t } = useTranslation()
  const label = t(`metadata.field.${field}`)
  const id = `metadata-${field}`
  const save = (next: ComicInfo[Field] | null) => {
    if (next !== value) onSave(next)
  }

  let control
  if (field === 'Manga' || field === 'BlackAndWhite' || field === 'AgeRating') {
    const values: readonly string[] =
      field === 'Manga'
        ? ['Unknown', 'No', 'Yes', 'YesAndRightToLeft']
        : field === 'BlackAndWhite'
          ? ['Unknown', 'No', 'Yes']
          : ageRatings
    // A rating is named as its rating system names it; the others in the interface's language.
    const choices = Object.fromEntries([
      [UNSET, t('metadata.unset')],
      ...values.map((choice) => [
        choice,
        field === 'AgeRating'
          ? choice
          : field === 'Manga'
            ? t(`metadata.choice.Manga.${choice as Manga}`)
            : t(`metadata.choice.BlackAndWhite.${choice as YesNo}`),
      ]),
    ])
    control = (
      <Choice
        value={(value as string | null) ?? UNSET}
        choices={choices}
        label={label}
        onChange={(next) => save(next === UNSET ? null : (next as ComicInfo[Field]))}
      />
    )
  } else {
    const shown = value === null ? '' : String(value)
    const commit = (text: string, reset: () => void) => {
      const trimmed = text.trim()
      if (trimmed === '') return save(null)
      if (whole.has(field) || field === 'CommunityRating') {
        const number = Number(trimmed)
        const valid = whole.has(field)
          ? Number.isInteger(number) && number >= 0
          : number >= 0 && number <= 5
        if (!Number.isFinite(number) || !valid) return reset()
        return save(number as ComicInfo[Field])
      }
      save(trimmed as ComicInfo[Field])
    }
    const placeholder = lists.has(field) ? t('metadata.listPlaceholder') : undefined
    control = long.has(field) ? (
      <Textarea
        id={id}
        key={shown}
        defaultValue={shown}
        rows={4}
        className='min-h-16 text-[11px]'
        onBlur={(event) => {
          const input = event.currentTarget
          commit(input.value, () => (input.value = shown))
        }}
      />
    ) : (
      <Input
        id={id}
        key={shown}
        defaultValue={shown}
        inputMode={
          whole.has(field) ? 'numeric' : field === 'CommunityRating' ? 'decimal' : undefined
        }
        placeholder={placeholder}
        className='h-7 text-[11px]'
        onBlur={(event) => {
          const input = event.currentTarget
          commit(input.value, () => (input.value = shown))
        }}
        onKeyDown={(event: KeyboardEvent<HTMLInputElement>) => {
          if (event.key === 'Enter') event.currentTarget.blur()
          if (event.key === 'Escape') {
            event.currentTarget.value = shown
            event.currentTarget.blur()
          }
        }}
      />
    )
  }

  return (
    <div className='grid min-w-0 gap-1'>
      <label
        htmlFor={id}
        className={
          changed ? 'text-[10px] font-medium text-primary' : 'text-[10px] text-muted-foreground'
        }
      >
        {label}
        {changed && <span className='sr-only'> ({t('metadata.changed')})</span>}
      </label>
      {control}
      {field === 'Count' && (
        <p className='text-[9px] leading-3.5 text-muted-foreground'>{t('metadata.countHint')}</p>
      )}
    </div>
  )
}

/** Asks whether to keep the project's metadata or take what an import found in its place. */
export function FoundMetadataDialog() {
  const { t } = useTranslation()
  const { found, close } = useFoundMetadata()
  const name = found?.Series ?? found?.Title ?? ''
  return (
    <AlertDialog open={found !== null} onOpenChange={(open) => !open && close()}>
      <AlertDialogContent size='sm'>
        <AlertDialogHeader>
          <AlertDialogTitle>{t('metadata.foundTitle')}</AlertDialogTitle>
          <AlertDialogDescription>
            {name ? t('metadata.foundNamed', { name }) : t('metadata.foundDescription')}
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>{t('metadata.keep')}</AlertDialogCancel>
          <AlertDialogAction
            onClick={() => {
              if (found) send(setComic, found)
              close()
            }}
          >
            {t('metadata.replace')}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  )
}
