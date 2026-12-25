# Stow Classic

Static website for Stow, based on the approved version 3 design.
Use this folder as a standalone Git repository or keep it under website/ in the Rust repo.

## Development

Use Node.js 20 or newer with npm. All scripts use Node built-ins. No package installation is needed.
Run the commands from the folder containing package.json.

    npm run dev

Open http://127.0.0.1:5173 and refresh after saving edits. Stop with Ctrl+C.
You can set PORT to use another port.

## Editing

- src/pages/ contains the four pages. Each file supplies the main content.
- src/layout.html wraps each page. Double braces insert named sections at build time.
- src/partials/ contains the shared header, navigation, sidebar, footer and release table.
- src/pages.json sets titles, descriptions and scripts for each page.
- src/public/styles.css controls colors, typography, layout and responsive rules.
- src/public/banner.js draws the pixel artwork. app.js controls the sample workspace.
- src/public/downloads.js fetches GitHub releases in the browser. The newest stable Windows
  build takes priority. If no stable build exists, the newest candidate is shown.
- src/release.json sets the fallback version and sizes when GitHub is unreachable.
  Update this file when changing the default release. Sizes are decimal MB.

To add a page, create src/pages/example.html with a main element, add an example entry
in src/pages.json and link to example.html from a shared navigation partial.

## Build, test and publish

    npm test
    npm run build
    npm run preview

The test command builds and checks local links, anchors, assets and package URLs.
Preview serves the built files at http://127.0.0.1:4173. npm start does the same.
Both servers bind to loopback for local use.

Commit the source folder, scripts, package.json, README and .gitignore.
Generated dist/ files are ignored. Build from a clean checkout for deployment.
If a page or asset was removed, clear old output in dist/ before rebuilding.

For a static host use npm run build as the build command and dist as the publish directory.
If using the Rust repository, set the host's project root to website/.
The deployed files work at the domain root or a subdirectory. No Node process is needed in production.
