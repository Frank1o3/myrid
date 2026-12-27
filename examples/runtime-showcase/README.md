# Myrid showcase

A multi-page project website built with TSX, CSS, and the Myrid browser runtime.

- `src/app.tsx` owns hash-based page selection with a runtime signal and owner-aware event listener.
- `src/pages/` contains home, architecture, packages, and getting-started pages.
- `src/components/` contains shared navigation, footer, cards, code panels, preview, and signal playground.
- `src/styles/` separates tokens, layout, components, page styling, motion, and responsive rules.

The app imports **only** `@myrid/runtime`. It does not load the router, UI, HTTP client, or realtime package. CSS provides the motion; no remote images, fonts, or animation libraries are required.

## Build

Run from the repository root:

```sh
npm install
npx tsc --project examples/runtime-showcase/tsconfig.json
cargo run -p myrid-cli -- build examples/runtime-showcase
```

The build writes `examples/runtime-showcase/dist/` with HTML, a manifest, and hashed browser assets. Its public base path is `/myrid/` for GitHub Pages.

## GitHub Pages

The repository workflow builds the project and deploys `dist/` when changes reach `main`. Pull requests run type checking and the production build but do not publish a deployment.

Before the first deployment, set **Settings → Pages → Build and deployment → Source → GitHub Actions**.
