import { describe, expect, it } from 'vitest'
import { cn } from '@/lib/utils'
describe('cn', () => {
  it('keeps the text colour when a token font size is merged in (small primary buttons)', () => {
    expect(cn('bg-text text-bg-base', 'h-7 px-2.5 text-small').split(' ')).toEqual(expect.arrayContaining(['text-bg-base', 'text-small']))
  })
  it('still resolves real conflicts', () => {
    expect(cn('text-small', 'text-body')).toBe('text-body')
    expect(cn('text-text', 'text-danger')).toBe('text-danger')
  })
})