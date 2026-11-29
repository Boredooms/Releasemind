/** Clerk components themed from the same tokens as the rest of the product (no hex values). */
export const clerkAppearance = {
  variables: {
    colorPrimary: 'var(--foreground)',
    colorBackground: 'var(--background-subtle)',
    colorInputBackground: 'var(--background)',
    colorInputText: 'var(--foreground)',
    colorText: 'var(--foreground)',
    colorTextSecondary: 'var(--muted-foreground)',
    colorNeutral: 'var(--foreground)',
    colorDanger: 'var(--destructive)',
    colorSuccess: 'var(--success)',
    colorTextOnPrimaryBackground: 'var(--background)',
    borderRadius: '10px',
    fontFamily: "'Geist Variable', system-ui, sans-serif",
    fontSize: '14px',
  },
  elements: {
    rootBox: { width: '100%' },
    cardBox: { width: '100%', boxShadow: 'none', border: '1px solid var(--border)', borderRadius: '16px' },
    card: { boxShadow: 'none', background: 'var(--background-subtle)' },
    headerTitle: { fontSize: '20px', letterSpacing: '-0.02em' },
    formButtonPrimary: { transition: 'transform 150ms cubic-bezier(0.23,1,0.32,1), background-color 150ms ease', '&:active': { transform: 'scale(0.97)' } },
    socialButtonsIconButton: { borderColor: 'var(--border)', '&:active': { transform: 'scale(0.97)' } },
    footer: { background: 'transparent' },
    footerAction: { background: 'transparent' },
  },
}
