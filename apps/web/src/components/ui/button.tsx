import type { ButtonHTMLAttributes, Ref } from 'react'
import SmoothButton from '@/components/smoothui/smooth-button'
import { cn } from '@/lib/utils'

/**
 * Product button. One API for every screen, rendered by SmoothUI's SmoothButton
 * (press scale 0.97, 150 ms ease-out, focus ring, reduced-motion aware).
 */
type Variant = 'primary' | 'secondary' | 'ghost' | 'danger'
type Size = 'sm' | 'md' | 'lg' | 'icon'

export interface ButtonProps extends Omit<ButtonHTMLAttributes<HTMLButtonElement>, 'color' | 'prefix'> {
  variant?: Variant
  size?: Size
  asChild?: boolean
  loading?: boolean
  ref?: Ref<HTMLButtonElement>
}

const VARIANT = {
  primary: { variant: 'solid' },
  secondary: { variant: 'outline' },
  ghost: { variant: 'ghost' },
  danger: { variant: 'soft', color: 'destructive' },
} as const

const SIZE = { sm: 'xs', md: 'sm', lg: 'default', icon: 'icon' } as const

export function Button({ variant = 'secondary', size = 'md', className, ...p }: ButtonProps) {
  const v = VARIANT[variant]
  return (
    <SmoothButton
      {...p}
      variant={v.variant}
      color={'color' in v ? v.color : undefined}
      size={SIZE[size]}
      className={cn(size === 'md' && 'h-8 rounded-lg px-3', size === 'icon' && 'size-8', className)}
    />
  )
}
