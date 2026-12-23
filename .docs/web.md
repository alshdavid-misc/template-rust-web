# Web

Architecture and conventions for the web UI under `src/cmd/serve/web/`.

# Architecture

Preact with TypeScript (`.tsx`) and SCSS, under `src/cmd/serve/web/`. There is no bundler: the server transpiles `.tsx`, `.ts` and `.scss` per request. Debug builds read the directory from disk; release builds embed it in the binary. Every file in it is public: never put secrets there.

```
web/
  vendor/<library>@<version>/   vendored, pre-bundled dependencies, declared in the import map in index.html
  docs/                         agent docs, see *Agent docs* in `AGENTS.md`
  components/                   presentational UI components
  partials/                     stateful UI components: overlays, sidebars and similar
  pages/                        one per route
  services/                     classes that manage application state
  index.html                    import map, global styles, mount point
  main.tsx                      bootstrap and route table
  style.scss                    style index
```

- `main.tsx` starts the application: it creates the services, provides them for injection and declares every route. Keep it flat, with no abstraction around startup, so the whole of it is visible in one file.
- A third-party module is vendored as a pre-bundled ES module in `vendor/<library>@<version>/` and mapped in the `index.html` import map. Add it to `package.json` `devDependencies` only for its types.
- No barrel files (`index.ts` re-exports). Import from the file that defines the item.
- Every relative import includes its file extension (`./pages/home.page.tsx`).
- Unknown paths fall back to `index.html` with `200`, so client-side routes work on reload.

## Components

- **Presentational** (`components/`): render props. Hooks only for trivial local state, such as an open/closed toggle.
- **Orchestrating** (`pages/`, `partials/`): MVC with `@alshdavid/rx` for reactivity.
  - The view model is a class in the same file as its view. Reactive fields are `@rx accessor` fields; assigning one re-renders the view. Dependencies come in through the constructor, and `onInit`/`onDestroy` handle the lifecycle.
  - The view function gets services with `useInject`, builds its view model with `useViewModel(ViewModel, [deps])`, and renders from it. It calls view model methods instead of holding logic or state itself.
  - Async/await, async iterators and other modern language features are fine.
- **Services** (`services/`): classes that own state shared across views, with reactive state as `@rx accessor` fields. `main.tsx` creates them and provides them with `router.inject`.

# Validation

A change to `.ts` or `.tsx` is unfinished until it type-checks and is formatted. The verifier runs this procedure:

1. `npm run typecheck`; fix errors.
2. `npm run format`.
3. Repeat from 1 until both pass, at most 5 iterations. Report a short summary: pass, or the remaining error and what was tried.
