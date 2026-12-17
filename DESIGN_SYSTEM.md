# Forge AI design system

## Product direction
Minimal, quiet AI workspace. The chat transcript is the primary surface. Avoid dashboard cards, gradients, decorative color, and heavy borders.

## Color
- Dark canvas: #000000
- Dark sidebar: #181818
- Dark elevated surface: #1F1F1F
- Dark border: #313131
- Light canvas: #FFFFFF
- Light sidebar: #F7F7F7
- Light elevated surface: #F1F1F1
- Light border: #E5E5E5
- Text uses high contrast neutral black/white with subdued neutral secondary text.

## Typography
Use Geist or Manrope when bundled font assets are added. Keep body copy readable, use medium/semibold weights, and avoid ultra-bold styling.

## Layout
- Desktop: persistent conversation sidebar and centered readable transcript.
- Mobile: full-width transcript with a slide-in conversation menu.
- Composer: rounded floating surface, multiline input, send action, safe-area and IME aware.
- Keep the transcript width comfortable on large screens.

## Interaction
- Respect reduced-motion preferences on web.
- Every visible control must have a real action or be visibly disabled.
- Preserve focus visibility and accessible labels.
- Android and web share the same component hierarchy; platform-specific keyboard/IME behavior remains native.
