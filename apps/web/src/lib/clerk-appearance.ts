/** Clerk components themed from semantic tokens (no hex values). */
export const clerkAppearance = {
  variables: {
    colorPrimary: 'var(--rm-text)',
    colorBackground: 'var(--rm-surface)',
    colorInputBackground: 'var(--rm-surface-inset)',
    colorInputText: 'var(--rm-text)',
    colorText: 'var(--rm-text)',
    colorTextSecondary: 'var(--rm-text-muted)',
    colorNeutral: 'var(--rm-text)',
    colorDanger: 'var(--rm-danger)',
    colorSuccess: 'var(--rm-success)',
    colorTextOnPrimaryBackground: 'var(--rm-bg-base)',
    borderRadius: '8px',
    fontFamily: 'Inter Variable, Inter, system-ui, sans-serif',
  },
  elements: {
    card: { border: '1px solid var(--rm-border)', boxShadow: 'none' },
    footer: { background: 'transparent' },
  },
}
