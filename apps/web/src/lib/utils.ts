import { clsx, type ClassValue } from 'clsx'
import { extendTailwindMerge } from 'tailwind-merge'
// The design tokens add font sizes named like colours (text-small, text-body…). Without telling
// tailwind-merge, `text-small` would be treated as a colour and silently drop e.g. `text-bg-base`.
const twMerge = extendTailwindMerge({
  extend: { classGroups: { 'font-size': [{ text: ['micro', 'small', 'body', 'h3', 'h2', 'h1', 'display'] }] } },
})
export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs))
}
export function shortId(id: string) {
  return id.slice(0, 8)
}