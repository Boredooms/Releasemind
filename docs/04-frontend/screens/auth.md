# Screens — Authentication

Covers: **Login**, **Registration**, **Forgot password**, **Accept invitation**. Inherits [frontend-design](../frontend-design.md).

## 1. Login (`/login`)

- **Purpose:** establish a Clerk session with the least friction, and explain why an account is needed.
- **Target user:** all roles, first and returning.
- **Information hierarchy:** product mark and one-line promise → primary OAuth buttons → email option → legal footer. Nothing else.
- **Layout:** centred 400 px column on `bg-base`; no imagery; a 1 px border card `surface`; below the card, a small status link and version chip.
- **Components:** `AuthCard`, `OAuthButton` (GitHub, Google), `EmailForm`, `InlineBanner`, `FooterLinks`.
- **Data:** none from ReleaseMind; Clerk session result only.
- **APIs:** Clerk; after success `GET /api/v1/me` to resolve org membership.
- **Loading:** button label → "Connecting…", other methods disabled, no layout change.
- **Empty:** not applicable.
- **Error:** `auth.jwks_unavailable` → banner "Sign-in temporarily unavailable" + retry; OAuth denial → inline message; unknown user after success → route to onboarding.
- **Permissions:** public.
- **Responsive:** card fills width with 16 px margins below 480 px; OAuth buttons stack.
- **Interactions:** Enter submits email form; `?redirect=` honoured after login (same-origin paths only).
- **Acceptance:** successful sign-in lands on `/app` or the redirect target; failed sign-in shows a specific message, never a generic one; page passes axe.

## 2. Registration (`/register`)

- **Purpose:** create the first account and immediately continue to organisation creation.
- **Target user:** new users, invited or self-served.
- **Hierarchy:** same as login; copy differs ("Create your workspace") and includes the two-step expectation ("1 account · 2 workspace").
- **Layout/components:** identical to Login with a `StepBadge` "Step 1 of 2".
- **Data/APIs:** Clerk sign-up; `POST /api/v1/organizations` on the next screen.
- **States:** loading (submitting), error (email taken → link to sign in), success → `/app/organizations?onboarding=1`.
- **Permissions:** public.
- **Acceptance:** after registration the user is authenticated and reaches onboarding without a second login.

## 3. Forgot password (`/forgot-password`)

- **Purpose:** start Clerk's reset flow.
- **Hierarchy:** single field + submit + "Back to sign in".
- **States:** idle, submitting, sent ("Check your email — link expires in 30 minutes"), error.
- **Security copy:** never reveals whether an address exists ("If an account exists, we sent a link").
- **Acceptance:** no account enumeration; response time similar for existing and non-existing emails (Clerk-handled).

## 4. Accept invitation (`/accept-invitation?token=…`)

- **Purpose:** join an existing organisation with the role assigned by the inviter.
- **Target user:** invited engineers, auditors.
- **Hierarchy:** organisation name + inviter + role (large, explicit) → accept button → "decline" secondary → expiry notice.
- **Layout:** centred card, 480 px; shows `Expires in 6 days` in `small`.
- **Data:** `GET /api/v1/invitations/{token}` (public with token) → `{ organization_name, role, invited_by, expires_at }`.
- **APIs:** `POST /api/v1/invitations/{token}/accept` (authenticated), `POST …/decline`.
- **States:** loading (validating), invalid/expired (with "Ask your admin to resend"), already member (link to `/app`), success → `/app` with org active.
- **Permissions:** token holder; accept requires a session (redirect to login preserving token).
- **Responsive:** card full width below 560 px.
- **Security:** token single-use; shown once; URL stripped from history after acceptance via `replaceState`.
- **Acceptance:** role is applied exactly as invited; expired token cannot be accepted; accepting twice yields "already a member".

## Shared design constraints

- No password fields in ReleaseMind UI beyond Clerk's embedded components (Clerk owns credential handling).
- Buttons full width; 40 px height; primary = accent.
- The auth shell never shows the app sidebar.
- Error text is `small` in danger colour with an icon, placed under the relevant control.

## Related documents

- [application-shell](../application-shell.md)
- [clerk-integration](../../07-integrations/clerk-integration.md)
