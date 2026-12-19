# Serving the observatories

The site is a plain static tree. Open [index.html](index.html) directly or serve this directory under any path prefix. The landing page reads a small adjacent [script](dial.js). The seven individual rooms each embed their own measurements and drawing code. The [paper](paper/index.html) uses three local vector figures. No build service, application server, cookies, analytics, access tokens, custom domain or external font is needed.

## GitHub Pages

After the publication changes have merged, an administrator can select **Settings → Pages → Build and deployment → Deploy from a branch → main → /docs → Save**. The [GitHub Pages publishing guide](https://docs.github.com/en/pages/getting-started-with-github-pages/configuring-a-publishing-source-for-your-github-pages-site) describes these settings. This checkout prepares the files and leaves the account setting to the owner. No deployment workflow is installed. The empty `.nojekyll` file keeps the tree static.

With the default project address, check `https://mila411.github.io/aether-architecture/` **after** the first deployment. Navigate to `frames/index.html#clocks`, `origin/index.html#cover` `fusion/index.html#future` and `backaction/index.html#equal`, and open the PDF. Test deep links from the address bar as well as from the landing page. Code and Markdown links in the hosted views point back to the repository. Data links stay in the project path. A fork should update the GitHub links.

## Refreshing the figures

Run the following from the repository root. The small Rust program reads three CSVs, checks the arrow counts and the shape classifications, and compares the saved exhibits. To replace the two derived files after reviewing new measurements, pass `--write`.

```sh
lab=$(mktemp -d)
rustc --edition 2021 -D warnings tools/plates.rs -o "$lab/plates"
"$lab/plates"
```

Use the reproduction instructions in [light](light/README.md), [frames](frames/README.md), [origin](origin/README.md), [resonance](resonance/README.md), [continuity](continuity/README.md) [fusion](fusion/README.md) and [backaction](backaction/README.md) to regenerate each room in a scratch directory. Keep the old data until the differences have been accounted for. The paper uses the repository figures [waiting](frames/waiting.svg), [silence](origin/silence.svg) and [reunion](paper/reunion.svg). For an updated PDF print [the paper](paper/index.html) in Chromium with A4 paper, 100% scale, backgrounds on, and browser headers and footers off. Verify internal links and the printed page count before committing.

A publication adds only public research material. Keep all credentials, private keys, raw machine logs, developer instructions and disposable broker data outside this tree.
