# AURA design system

The design direction follows the requested AI chat workspace: calm, minimal, monochrome, and conversation-first. The design rules are informed by the user's requested AI Design Skills reference: https://github.com/elayadesign/ai-design-skills.

## Visual rules
- Black is the default theme; users can switch to white/light theme.
- No gradients, neon colors, decorative dashboards, or unnecessary cards.
- Keep the conversation transcript as the main surface.
- Mobile: compact top bar, slide-in conversation history, bottom composer.
- Desktop: persistent left conversation sidebar and centered readable transcript.
- Composer stays visually distinct, rounded and keyboard-aware.
- Chat bubbles, action menus and typography remain consistent between Android and web.

## Color tokens

| Token | Dark | Light |
|---|---|---|
| Surface / Canvas | #000000 | #FFFFFF |
| Surface / Sidebar | #181818 | #F7F7F7 |
| Surface / Raised | #1F1F1F | #F1F1F1 |
| Border / Default | #313131 | #E5E5E5 |
| Text / Primary | #F5F5F5 | #111111 |
| Text / Secondary | #A0A0A0 | #666666 |

## Layout tokens
- Spacing scale: 4, 8, 12, 16, 24, 32, 48.
- Radius scale: 8, 12, 16, 24 and full.
- Minimum interactive target: 44dp.
- Use one type family throughout the product.
- Keep body text readable and line-height generous.

## Functional rules
- Every visible menu action must work.
- Archive must preserve a conversation in the Archived view.
- Delete must remove the conversation from the active and archived list.
- Theme changes must update every screen and component.
- Do not add model selection, model downloads, or AI provider settings until the AI phase.
- Keep shared UI in commonMain; platform-specific code is only for native/browser entry points.
