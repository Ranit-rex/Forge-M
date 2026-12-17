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


## ChatGPT-style conversation workspace

The UI follows the supplied conversational AI specification while remaining native Compose Multiplatform.

### Implemented layout
- Desktop history rail is 260dp and can be collapsed from the workspace header.
- Mobile history remains an off-canvas panel over a dimmed backdrop, 280dp wide.
- Main conversation and composer share a centered 768dp maximum reading width.
- The welcome state is vertically centered and uses compact prompt suggestions.
- The composer remains keyboard-aware and expands vertically up to its configured height.
- Touch controls use a minimum 44dp target where applicable.
- Dark mode remains the default; light mode uses the neutral white palette.

### Visual tokens
| Token | Dark | Light |
|---|---|---|
| Canvas | #212121 | #FFFFFF |
| Sidebar | #171717 | #F9F9F9 |
| Raised surface | #2F2F2F | #F4F4F4 |
| Hover surface | #3A3A3A | #ECECEC |
| Primary text | #ECECEC | #0D0D0D |
| Secondary text | #B4B4B4 | #676767 |
| Subtle border | rgba(255,255,255,0.1) | rgba(0,0,0,0.08) |

### Deliberate phase limits
- No provider selector, model download, AI response streaming, voice input, file upload, or share action is shown until its backing feature exists.
- The current build is a chat UI preview. Do not present disabled or decorative controls as working features.
- Markdown rendering, code syntax highlighting, message regeneration/ratings, pinned chats, recency grouping, and persistent cloud history are follow-up work.

## Full ChatGPT-style screen map (AURA)

This is the canonical screen map for the next UI implementation pass. It applies to Android and browser builds through the shared Compose UI.

### 1. Application shell
- Root is a viewport-filling shell; the transcript scrolls independently and the composer remains anchored above system navigation/IME insets.
- Desktop uses a 260dp history rail and a flexible workspace. Mobile uses a left off-canvas drawer with a dimmed scrim and Escape/back dismissal.
- The top bar is compact and remains inside the workspace. Do not show a fake model selector: AURA has no model routing in this phase.

### 2. Sidebar, top to bottom
- Header actions: close/collapse, search history, create a new chat.
- Product destinations (Explore GPTs, Library, Projects) are not displayed until those destinations exist.
- Search filters both conversation title and message preview.
- History is scrollable, with Today, Yesterday, Previous 7 Days and Previous 30 Days sections when reliable timestamps exist. Do not fabricate dates; current in-memory preview data may use a single Recent group until timestamps/persistence are implemented.
- Conversation overflow: Rename, Archive/Unarchive, Share (only when share links exist), Delete. Do not show non-working menu items.
- Bottom profile strip opens account/settings navigation. Do not claim a subscription tier or expose a real account identity unless authentication supplies it.

### 3. Workspace header
- Leading sidebar toggle and AURA workspace label.
- Theme action is available.
- Temporary chat and public Share are hidden until their state/storage/link flows are implemented.
- Do not show Auto/Fast/Thinking model options before model routing exists.

### 4. Conversation canvas
- Empty state is centered with a concise greeting and prompt suggestions.
- User messages are right aligned in a neutral rounded surface, capped to about 75% of the reading width.
- Assistant messages are full-width, without a bubble, and use readable 15–16sp text with generous line height.
- Message action affordances must only be shown when they have real behavior. Copy is available for messages; edit, regenerate, ratings, read-aloud and share remain hidden until implemented.
- Rich Markdown, responsive tables, syntax-highlighted code blocks and code-copy headers are required when assistant response rendering is introduced.

### 5. Composer
- Centered to the same 768dp reading column, rounded and fixed to the bottom with IME/navigation insets.
- Multiline input grows within a bounded height; Enter sends and Shift+Enter inserts a newline where platform input APIs support it.
- Send is enabled only for non-empty drafts.
- Attachment, web search, deep research, image generation, microphone and voice-mode controls are not shown until their integrations work.

### 6. Settings information architecture
The settings surface is organized into General, Notifications, Personalization, Speech / Voice, Data Controls, Connected Apps and Security.
- General: theme (System/Light/Dark when system mode is supported), language only when localization exists, and clear/archive controls only when backed by real history storage.
- Notifications: show only after notification permissions and delivery are implemented.
- Personalization: custom instructions and memory controls only after those settings are persisted and used.
- Speech / Voice: only after speech services exist.
- Data Controls: export/delete-account actions require real account/data lifecycle endpoints. Never imply account deletion or export is available without them.
- Connected Apps / Security: show providers and MFA controls only when actual integrations and auth flows exist.
- For the current UI-preview phase, settings may expose the working theme preference and clearly explain unavailable sections; do not create decorative toggles.

### 7. Interaction and accessibility
- Icon-only actions require meaningful accessibility descriptions and at least 44dp touch targets on mobile.
- Keyboard/back behavior dismisses menus and drawers before navigating away.
- Keep focus visible, contrast AA, and all visible controls actionable.
- Preserve the monochrome token system and avoid gradients, decorative cards and false feature affordances.

### 8. Phase gates
Phase A (current): chat UI preview, draft composition, session-only local conversation list, rename/archive/delete/search and theme.
Phase B: persistent history, accurate timestamps and history groups, profile/settings persistence.
Phase C: cloud AI, streaming, Markdown/code rendering, model routing and response actions.
Phase D: attachments, voice, temporary chats, public share links, tools, connected apps and account/data controls.

### Profile menu and settings presentation
- The bottom-left profile strip opens a compact account menu anchored to the profile row.
- The preview exposes only the Settings destination because AURA does not yet have subscription, help-center, or logout/account identity integrations. Do not display a fabricated Free/Plus plan or account email.
- Settings opens a centered, rounded, two-pane dialog on wide screens: a fixed category rail on the left and the selected settings content on the right. On narrow screens, preserve readable content and allow the category navigation to adapt without horizontal clipping.
- Categories are General, Notifications, Personalization, Speech / Voice, Data Controls, Connected Apps, and Security.
- General exposes the working Light/Dark theme control and truthful preview/history limitations. Other categories explain their integration prerequisites and contain no fake switches, buttons, or selectable provider rows.
- Dismissal works from Done, the close affordance, and the platform back action. Keep the active category visible and preserve it while the dialog remains open.

