# Component Architecture

## Purpose

Define component categories, composition rules, prop conventions and where state may live.

## Scope

Component design. Inventory in [component-library](component-library.md).

## Categories

| Category | Location | Rules |
| --- | --- | --- |
| Primitive | `components/ui` | No domain knowledge; token-styled; Radix-based; fully controlled |
| Layout | `components/layout` | Shell, page templates, grid wrappers; no data fetching |
| Composite | `components/{release,charts,tables}` | Domain-aware but presentational; receive data via props |
| Feature | `features/*/components` | May use queries/mutations; compose composites |
| Route | `routes/*` | Wire data + feature components; the only place errors are routed |

Dependency rule: primitive ← layout ← composite ← feature ← route. Never the reverse.

## Prop conventions

```ts
type MetricCardProps = {
  label: string;
  value: string | number | null;
  unit?: string;
  threshold?: { value: number; comparator: "lte" | "gte" };
  windowStart: string;
  source: "real" | "synthetic";
  status: "pass" | "fail" | "unknown";
  isLoading?: boolean;
};
```

- Explicit `isLoading` rather than `data | undefined` unions, so every state is designed.
- `null` value renders `—` with a tooltip reason, never `0`.
- No `any`; discriminated unions for variants (`variant: "success" | "warning" | "danger" | "neutral"`).
- Children only for layout components; data components take props.

## State placement

| State | Where |
| --- | --- |
| Server data | TanStack Query in feature hooks |
| URL state (filters, tabs) | router search params |
| Cross-page UI state (sidebar, density, palette) | Zustand |
| Form state | React Hook Form |
| Ephemeral component state | `useState` inside the component |

Rule: a component never fetches data unless it is a feature component; a composite never mutates.

## Composition patterns

- **Slot pattern** for page headers: `<PageHeader title actions breadcrumbs />`.
- **Compound components** for tables (`DataTable`, `DataTable.Toolbar`, `DataTable.Body`) mirroring TanStack Table primitives.
- **Render prop for chart tooltips** to keep formatting consistent.
- **Controlled dialogs**: open state owned by the route or feature hook, not the dialog itself, so the palette and shortcuts can control them.

## Accessibility contract

Every interactive component:

- has a visible focus state (`accent` ring),
- forwards refs,
- has `aria-*` props passthrough,
- includes `aria-label` when icon-only,
- supports keyboard activation (Enter/Space) and Escape for dismissibles.

## Theming

Components use Tailwind classes bound to tokens. No component has a theme prop; theme is a document-level attribute.

## Testing contract

| Category | Test type |
| --- | --- |
| Primitive | RTL behaviour + a11y roles |
| Composite | render states (loading/empty/error/data) |
| Feature | mocked API via MSW |
| Route | integration with router memory history |

## Dependencies

[component-library](component-library.md).

## Acceptance criteria

- Dependency direction enforced by eslint `no-restricted-imports`.
- Every composite has a story/fixture for each state.
- No composite imports a feature module.

## Related documents

- [frontend-state-management](frontend-state-management.md)
- [frontend-testing](frontend-testing.md)
