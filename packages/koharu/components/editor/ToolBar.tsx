'use client'

import {
  Brush,
  createLucideIcon,
  Eraser,
  Hand,
  Lasso,
  Link,
  PaintRoller,
  Minus,
  MousePointer2,
  PanelLeft,
  PanelTop,
  Pipette,
  Plus,
  RotateCw,
  ScanText,
  SplinePointer,
  SquareDashed,
  Stamp,
  Type,
  WandSparkles,
} from 'lucide-react'
import { useTranslation } from 'react-i18next'

import { ColorWell } from '@/components/controls/ColorWell'
import { send, usePage } from '@/lib/queries'
import { useKeyboard, useShortcut } from '@/lib/shortcuts'
import {
  maxBrushDiameter,
  MIN_BRUSH_DIAMETER,
  useKoharuStore,
  type CanvasTool,
  type ToolbarDock,
} from '@/lib/store'
import { commands } from '@koharu/ipc/protocol'
import { Button } from '@koharu/ui/components/button'
import { Checkbox } from '@koharu/ui/components/checkbox'
import {
  NumberField,
  NumberFieldDecrement,
  NumberFieldGroup,
  NumberFieldIncrement,
  NumberFieldInput,
} from '@koharu/ui/components/number-field'
import {
  Popover,
  PopoverContent,
  PopoverTitle,
  PopoverTrigger,
} from '@koharu/ui/components/popover'
import { Slider } from '@koharu/ui/components/slider'
import { Toggle } from '@koharu/ui/components/toggle'
import { Tooltip, TooltipContent, TooltipTrigger } from '@koharu/ui/components/tooltip'
import { clamp } from '@koharu/ui/lib/utils'

/** Photoshop's Remove tool icon, the Spot Healing Brush's band-aid across the corner with a
 * sparkle, drawn from Lucide's band-aid and its sparkles' plus. */
const Remove = createLucideIcon('remove-tool', [
  [
    'rect',
    {
      x: '5',
      y: '9',
      width: '17',
      height: '9',
      rx: '2',
      transform: 'rotate(-45 13.5 13.5)',
      key: 'band',
    },
  ],
  ['path', { d: 'M10.5 9v9M16.5 9v9', transform: 'rotate(-45 13.5 13.5)', key: 'pad' }],
  [
    'path',
    {
      d: 'M12.5 12.5h.01M14.5 12.5h.01M12.5 14.5h.01M14.5 14.5h.01',
      transform: 'rotate(-45 13.5 13.5)',
      key: 'holes',
    },
  ],
  ['path', { d: 'M5 1.5v5M2.5 4h5', key: 'sparkle' }],
])

const tools = [
  ['select', MousePointer2],
  ['direct_select', SplinePointer],
  ['marquee', SquareDashed],
  ['lasso', Lasso],
  ['magic_wand', WandSparkles],
  ['text', Type],
  ['block', ScanText],
  ['draw', Brush],
  ['eraser', Eraser],
  ['color_picker', Pipette],
  ['remove', Remove],
  ['clone_stamp', Stamp],
  ['format_painter', PaintRoller],
  ['pan', Hand],
  ['rotate', RotateCw],
] as const satisfies ReadonlyArray<readonly [CanvasTool, typeof MousePointer2]>

/** The side popovers and tooltips open toward: away from the bar, into the canvas. */
function away(dock: ToolbarDock) {
  return dock === 'top' ? 'bottom' : 'right'
}

export function ToolBar() {
  const { t } = useTranslation()
  const page = usePage().data
  const active = useKoharuStore((state) => state.tool)
  const brush = useKoharuStore((state) => state.brush)
  const setTool = useKoharuStore((state) => state.setTool)
  const setBrush = useKoharuStore((state) => state.setBrush)
  // Fork addition: the bar floats down the canvas's left, or lies along its top, outside the
  // canvas, which a wide page fills from side to side.
  const dock = useKoharuStore((state) => state.toolbarDock)
  const setDock = useKoharuStore((state) => state.setToolbarDock)
  const keyboard = useKeyboard()
  // Clear of the canvas's rulers, 16 pixels along its top and left, while they show.
  const rulers = useKoharuStore((state) => state.rulers)
  const top = dock === 'top'
  const side = away(dock)
  const DockIcon = top ? PanelLeft : PanelTop
  const dockLabel = top ? t('tools.dockLeft') : t('tools.dockTop')

  return (
    <aside
      className={
        top
          ? 'flex h-11 shrink-0 items-center gap-1 overflow-x-auto border-b border-border/80 bg-[var(--surface-toolbar)] px-2'
          : `absolute z-20 flex w-11 flex-col rounded-2xl border border-border bg-[var(--surface-floating)] p-1 shadow-[var(--shadow-toolrail)] ${rulers ? 'top-7 left-7' : 'top-3 left-3'}`
      }
    >
      <div className={top ? 'flex items-center px-0.5' : 'flex flex-col items-center py-0.5'}>
        {tools.map(([tool, Icon]) => (
          <div key={tool} className='contents'>
            {/* The view's tools apart from the page's. */}
            {tool === 'pan' && (
              <span className={top ? 'mx-1 h-5 w-px bg-border' : 'my-1 h-px w-5 bg-border'} />
            )}
            <Tooltip>
              <TooltipTrigger
                render={
                  <Button
                    type='button'
                    variant='ghost'
                    size='icon'
                    disabled={!page}
                    aria-label={t(`tools.${tool}`)}
                    data-active={active === tool}
                    className='relative text-muted-foreground hover:bg-foreground/[0.06] hover:text-foreground disabled:opacity-30 data-[active=true]:bg-accent data-[active=true]:text-accent-foreground'
                    onClick={() => setTool(tool)}
                    // A double click on Rotate View puts the view upright, as Photoshop's does.
                    onDoubleClick={tool === 'rotate' ? () => send(commands.resetView) : undefined}
                  />
                }
              >
                <Icon className='size-4' />
              </TooltipTrigger>
              <TooltipContent side={side}>
                {t(`tools.${tool}`)}
                <span className='ml-2 opacity-60'>{keyboard.label(tool)}</span>
              </TooltipContent>
            </Tooltip>
          </div>
        ))}
      </div>

      {/* The active tool's options, as Photoshop's options bar has them. */}
      <div
        className={
          top
            ? 'flex items-center gap-1 border-l border-border/80 px-1.5'
            : 'flex flex-col items-center gap-1 border-t border-border/80 py-1.5'
        }
      >
        {active === 'magic_wand' ? (
          <WandOptions side={side} />
        ) : (
          <>
            {/* The clone stamp copies its colours from the page. */}
            {active !== 'clone_stamp' && (
              <ColorWell
                value={brush.color}
                side={side}
                onChange={(color) => setBrush({ ...brush, color })}
              />
            )}
            <BrushSize
              value={brush.diameter}
              side={side}
              onChange={(diameter) => setBrush({ ...brush, diameter })}
            />
            {active === 'clone_stamp' && <Aligned side={side} />}
          </>
        )}
      </div>

      <div
        className={
          top
            ? 'ml-auto flex items-center border-l border-border/80 pl-1.5'
            : 'flex flex-col items-center border-t border-border/80 pt-1'
        }
      >
        <Tooltip>
          <TooltipTrigger
            render={
              <Button
                type='button'
                variant='ghost'
                size='icon'
                aria-label={dockLabel}
                className='text-muted-foreground hover:bg-foreground/[0.06] hover:text-foreground'
                onClick={() => setDock(top ? 'left' : 'top')}
              />
            }
          >
            <DockIcon className='size-4' />
          </TooltipTrigger>
          <TooltipContent side={side}>{dockLabel}</TooltipContent>
        </Tooltip>
      </div>
    </aside>
  )
}

/** How far [ and ] step the brush, by the size it's at, as users find Photoshop's: a pixel up to
 * 10, then 5 up to 50, 10 up to 100, 25 up to 200, 50 up to 300, and 100 past that. */
const brushSteps = [
  [10, 1],
  [50, 5],
  [100, 10],
  [200, 25],
  [300, 50],
] as const

function BrushSize({
  value,
  side,
  onChange,
}: {
  value: number
  side: 'bottom' | 'right'
  onChange: (value: number) => void
}) {
  const { t } = useTranslation()
  const roundedValue = Math.round(value)
  const page = usePage().data
  const maxSize = maxBrushDiameter(page?.size ?? { width: 2048, height: 2048 })
  // Photoshop's brush picker shows the tip over its size; the tip grows with the size, up to
  // its box at the page's largest brush.
  const tip = clamp(2 + (16 * value) / maxSize, 2, 18)
  useShortcut(
    ['smallerBrush', 'biggerBrush'],
    (shortcut) => {
      const up = shortcut === 'biggerBrush'
      const step = brushSteps.find(([below]) => (up ? value < below : value <= below))?.[1] ?? 100
      onChange(Math.max(value + (up ? step : -step), MIN_BRUSH_DIAMETER))
    },
    { preventDefault: true },
  )

  return (
    <Popover>
      <Tooltip>
        <PopoverTrigger
          render={
            <TooltipTrigger
              render={
                <Button
                  type='button'
                  variant='ghost'
                  size='icon'
                  aria-label={t('tools.brushSizePixels', { size: roundedValue })}
                  className='h-auto w-8 flex-col gap-1 rounded-lg py-1.5 font-sans text-[11px] leading-none font-medium tracking-[-0.02em] text-muted-foreground tabular-nums hover:bg-foreground/[0.06] hover:text-foreground'
                />
              }
            >
              <span className='grid size-[18px] place-items-center'>
                <span className='rounded-full bg-current' style={{ width: tip, height: tip }} />
              </span>
              {roundedValue}
            </TooltipTrigger>
          }
        />
        <TooltipContent side={side}>
          {t('tools.brushSizeShort', { size: roundedValue })}
        </TooltipContent>
      </Tooltip>
      <PopoverContent side={side} align='center' sideOffset={8} className='w-48'>
        <div className='flex items-center justify-between gap-3'>
          <PopoverTitle className='text-[11px]'>{t('tools.brushSize')}</PopoverTitle>
          <NumberField
            min={MIN_BRUSH_DIAMETER}
            step={1}
            value={roundedValue}
            className='w-20'
            onValueChange={(next) => {
              if (next !== null) onChange(Math.max(next, MIN_BRUSH_DIAMETER))
            }}
          >
            <NumberFieldGroup className='h-7'>
              <NumberFieldDecrement aria-label={t('tools.decreaseBrushSize')}>
                <Minus />
              </NumberFieldDecrement>
              <NumberFieldInput aria-label={t('tools.brushSizeInput')} />
              <NumberFieldIncrement aria-label={t('tools.increaseBrushSize')}>
                <Plus />
              </NumberFieldIncrement>
            </NumberFieldGroup>
          </NumberField>
        </div>
        <Slider
          aria-label={t('tools.brushSize')}
          min={MIN_BRUSH_DIAMETER}
          max={maxSize}
          step={1}
          value={value}
          className='py-1 [&_[data-slot=slider-thumb]]:size-2.5'
          onValueChange={onChange}
        />
      </PopoverContent>
    </Popover>
  )
}

/** The magic wand's options, as Photoshop's: its Tolerance, which the button shows, and
 * Contiguous and Anti-alias. */
function WandOptions({ side }: { side: 'bottom' | 'right' }) {
  const { t } = useTranslation()
  const wand = useKoharuStore((state) => state.wand)
  const setWand = useKoharuStore((state) => state.setWand)
  const tolerance = (value: number) => setWand({ tolerance: Math.round(clamp(value, 0, 255)) })

  return (
    <Popover>
      <Tooltip>
        <PopoverTrigger
          render={
            <TooltipTrigger
              render={
                <Button
                  type='button'
                  variant='ghost'
                  size='icon'
                  aria-label={t('tools.toleranceValue', { tolerance: wand.tolerance })}
                  className='h-auto w-8 flex-col gap-1 rounded-lg py-1.5 font-sans text-[11px] leading-none font-medium tracking-[-0.02em] text-muted-foreground tabular-nums hover:bg-foreground/[0.06] hover:text-foreground'
                />
              }
            >
              <WandSparkles className='size-[18px]' />
              {wand.tolerance}
            </TooltipTrigger>
          }
        />
        <TooltipContent side={side}>
          {t('tools.toleranceValue', { tolerance: wand.tolerance })}
        </TooltipContent>
      </Tooltip>
      <PopoverContent side={side} align='center' sideOffset={8} className='w-52'>
        <div className='flex items-center justify-between gap-3'>
          <PopoverTitle className='text-[11px]'>{t('tools.tolerance')}</PopoverTitle>
          <NumberField
            min={0}
            max={255}
            step={1}
            value={wand.tolerance}
            className='w-20'
            onValueChange={(next) => {
              if (next !== null) tolerance(next)
            }}
          >
            <NumberFieldGroup className='h-7'>
              <NumberFieldDecrement aria-label={t('tools.decreaseTolerance')}>
                <Minus />
              </NumberFieldDecrement>
              <NumberFieldInput aria-label={t('tools.tolerance')} />
              <NumberFieldIncrement aria-label={t('tools.increaseTolerance')}>
                <Plus />
              </NumberFieldIncrement>
            </NumberFieldGroup>
          </NumberField>
        </div>
        <Slider
          aria-label={t('tools.tolerance')}
          min={0}
          max={255}
          step={1}
          value={wand.tolerance}
          className='py-1 [&_[data-slot=slider-thumb]]:size-2.5'
          onValueChange={tolerance}
        />
        <label className='flex items-center gap-2 text-[11px]'>
          <Checkbox
            checked={wand.contiguous}
            onCheckedChange={(contiguous) => setWand({ contiguous })}
          />
          {t('tools.contiguous')}
        </label>
        <label className='flex items-center gap-2 text-[11px]'>
          <Checkbox
            checked={wand.antialias}
            onCheckedChange={(antialias) => setWand({ antialias })}
          />
          {t('tools.antialias')}
        </label>
      </PopoverContent>
    </Popover>
  )
}

/** The clone stamp's Aligned, as Photoshop's: on, every stroke keeps the first one's offset from
 * the source; off, each starts again from it. */
function Aligned({ side }: { side: 'bottom' | 'right' }) {
  const { t } = useTranslation()
  const aligned = useKoharuStore((state) => state.stamp.aligned)
  const setStamp = useKoharuStore((state) => state.setStamp)

  return (
    <Tooltip>
      <TooltipTrigger
        render={
          <Toggle
            aria-label={t('tools.aligned')}
            pressed={aligned}
            onPressedChange={(pressed) => setStamp({ aligned: pressed })}
            className='size-8 p-0 text-muted-foreground hover:bg-foreground/[0.06] hover:text-foreground aria-pressed:bg-accent aria-pressed:text-accent-foreground'
          />
        }
      >
        <Link className='size-4' />
      </TooltipTrigger>
      <TooltipContent side={side}>{t('tools.aligned')}</TooltipContent>
    </Tooltip>
  )
}
