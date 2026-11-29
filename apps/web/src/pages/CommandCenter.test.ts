import { describe, expect, it } from 'vitest'
import { ladderFill } from '@/pages/CommandCenter'
describe('ladderFill', () => {
  it('aligns each canonical stage with its evenly spaced label', () => {
    expect(ladderFill(null)).toBe(0)
    expect(ladderFill(0)).toBe(0)
    expect(ladderFill(1)).toBeCloseTo(1 / 6)
    expect(ladderFill(5)).toBeCloseTo(2 / 6)
    expect(ladderFill(25)).toBeCloseTo(4 / 6)
    expect(ladderFill(100)).toBe(1)
  })
  it('interpolates between stages', () => {
    // 15 is a third of the way from 10 (3/6) to 25 (4/6)
    expect(ladderFill(15)).toBeCloseTo((3 + 1 / 3) / 6)
  })
})