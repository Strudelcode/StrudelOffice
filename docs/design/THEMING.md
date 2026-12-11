# StrudelOffice visual theme

## Brand rule

Each application keeps its own supplied StrudelOffice app identity and uses the logo's primary color as a restrained accent. The base interface remains neutral and professional; the accent is for identity and interaction feedback, not large colored panels.

| App | Accent family | Intended use |
|---|---|---|
| StrudelText | Orange | App identity, selected ribbon tab, focused controls, text selection and links |
| StrudelSheets | Green | App identity, selected ribbon tab, focused controls, selection and links |
| StrudelSlides | Violet | App identity, selected ribbon tab, focused controls, selection and links |

Use the original user-provided artwork unchanged. Do not redraw, approximate, replace or generate substitute app logos. Keep logos as assets; do not build a logo from text or emoji.

## Shared visual language

- Neutral light and dark surfaces with clear contrast.
- Consistent spacing, typography, control heights, corner radii and focus indicators.
- Accent color appears in small, purposeful places: active tab underline, focused/selected state, subtle hover, hyperlinks and app identity.
- Avoid full-window accent backgrounds, excessive gradients, excessive cards and decorative separators.
- All three applications share the same shell behavior while retaining their own domain-specific ribbon controls.
- Keyboard focus must remain visible and must not rely on color alone.

## Current implementation

`crates/office-ui` defines the three app accent tokens and `apply_theme` applies restrained selection, hover, active-control and hyperlink styling. StrudelText uses the same shared theme entry point.

The supplied original logo files still need to be added to the repository as binary assets. The accent tokens are not a replacement for the logos.

## Acceptance

- The app identity color matches the supplied logo's primary color.
- Text and controls remain readable in light and dark themes.
- Focus, selected, hover and active states are distinguishable.
- No app uses another app's accent token.
- UI screenshots are reviewed on Windows, macOS and Linux at common DPI scales.
