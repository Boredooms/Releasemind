import { forwardRef, type ButtonHTMLAttributes } from 'react'
import { Slot } from '@radix-ui/react-slot'
import { cva, type VariantProps } from 'class-variance-authority'
import { cn } from '@/lib/utils'

const button = cva(
  'inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-md text-body font-medium transition-[background-color,border-color,color,transform] duration-base ease-out active:scale-[0.98] disabled:pointer-events-none disabled:opacity-45',
  {
    variants: {
      variant: {
        primary: 'bg-text text-bg-base hover:bg-text/90',
        secondary: 'border border-border-strong bg-surface-raised text-text hover:bg-surface hover:border-text-faint',
        ghost: 'text-text-muted hover:bg-surface-raised hover:text-text',
        danger: 'border border-danger/50 bg-danger-subtle text-danger hover:bg-danger/20',
      },
      size: { sm: 'h-7 px-2.5 text-small', md: 'h-8 px-3', lg: 'h-10 px-4', icon: 'h-8 w-8' },
    },
    defaultVariants: { variant: 'secondary', size: 'md' },
  },
)

export interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement>, VariantProps<typeof button> {
  asChild?: boolean
}

export const Button = forwardRef<HTMLButtonElement, ButtonProps>(({ className, variant, size, asChild, ...p }, ref) => {
  const C = asChild ? Slot : 'button'
  return <C ref={ref} className={cn(button({ variant, size }), className)} {...p} />
})
Button.displayName = 'Button'