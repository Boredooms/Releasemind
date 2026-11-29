import type { Config } from 'tailwindcss'
import animate from 'tailwindcss-animate'

// Semantic tokens only (docs/04-frontend/design-tokens.md). Components never use hex values.
export default {
  darkMode: ['class'],
  content: ['./index.html', './src/**/*.{ts,tsx}'],
  theme: {
    extend: {
      colors: {
        bg: { base: 'var(--rm-bg-base)', subtle: 'var(--rm-bg-subtle)' },
        surface: { DEFAULT: 'var(--rm-surface)', raised: 'var(--rm-surface-raised)', inset: 'var(--rm-surface-inset)' },
        border: { DEFAULT: 'var(--rm-border)', strong: 'var(--rm-border-strong)' },
        text: { DEFAULT: 'var(--rm-text)', muted: 'var(--rm-text-muted)', faint: 'var(--rm-text-faint)' },
        accent: { DEFAULT: 'var(--rm-accent)', subtle: 'var(--rm-accent-subtle)' },
        success: { DEFAULT: 'var(--rm-success)', subtle: 'var(--rm-success-subtle)' },
        warning: { DEFAULT: 'var(--rm-warning)', subtle: 'var(--rm-warning-subtle)' },
        danger: { DEFAULT: 'var(--rm-danger)', subtle: 'var(--rm-danger-subtle)' },
        neutral: { DEFAULT: 'var(--rm-neutral)', subtle: 'var(--rm-neutral-subtle)' },
      },
      borderRadius: { sm: '4px', md: '8px', lg: '12px' },
      fontFamily: {
        sans: ['Inter Variable', 'Inter', 'ui-sans-serif', 'system-ui', 'sans-serif'],
        mono: ['JetBrains Mono Variable', 'JetBrains Mono', 'ui-monospace', 'monospace'],
      },
      fontSize: {
        micro: ['11px', { lineHeight: '14px', letterSpacing: '0.02em', fontWeight: '500' }],
        small: ['12px', '16px'],
        body: ['13.5px', '20px'],
        h3: ['14px', { lineHeight: '20px', fontWeight: '600' }],
        h2: ['17px', { lineHeight: '24px', fontWeight: '600' }],
        h1: ['22px', { lineHeight: '28px', fontWeight: '600' }],
        display: ['32px', { lineHeight: '38px', fontWeight: '600' }],
      },
      transitionTimingFunction: { out: 'cubic-bezier(0.2, 0, 0, 1)' },
      transitionDuration: { fast: '120ms', base: '160ms', slow: '200ms' },
    },
  },
  plugins: [animate],
} satisfies Config