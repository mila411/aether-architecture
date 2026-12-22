# Serving the observatories

The site is a plain static tree. Open [index.html](index.html) directly or serve this directory under any path prefix. The landing page reads a small adjacent [script](dial.js). The twenty-one individual rooms each embed their own measurements and drawing code. The [long report](paper/index.html) uses five local vector figures and the [short manuscript](paper/sigbovik/index.html) uses three. No build service, application server, cookies, analytics, access tokens, custom domain or external font is needed.

## GitHub Pages

After the publication changes have merged, an administrator can select **Settings → Pages → Build and deployment → Deploy from a branch → main → /docs → Save**. The [GitHub Pages publishing guide](https://docs.github.com/en/pages/getting-started-with-github-pages/configuring-a-publishing-source-for-your-github-pages-site) describes these settings. This checkout prepares the files and leaves the account setting to the owner. No deployment workflow is installed. The empty `.nojekyll` file keeps the tree static.

With the default project address, check `https://mila411.github.io/aether-architecture/` **after** the first deployment. Navigate to `frames/index.html#clocks`, `origin/index.html#cover`, `fusion/index.html#future`, `backaction/index.html#equal`, `afterlight/index.html#shared`, `recall/index.html#leak`, `refrain/index.html#timing`, `undertone/index.html#guide`, `ember/index.html#failure`, `kindling/index.html#crossing`, `wake/index.html#order`, `vigil/index.html#exchange`, `accord/index.html#eye`, `vane/index.html#read`, `shoal/index.html#sheet`, `foam/index.html#remnants`, `spindrift/index.html#distance` and `fathom/index.html#ruler`, and open the PDF. Test deep links from the address bar as well as from the landing page. Code links point back to the repository. Data links and the Markdown evidence links in Recall, Refrain, Undertone, Ember, Kindling and Wake stay in the project path, so the same files are accessible from an offline copy. A fork should update the GitHub links.

## Short manuscript

The [draft for SIGBOVIK](paper/sigbovik/README.md) has its own HTML, three monochrome figures and a six-page PDF. Use the figure check in the draft guide before printing. The original report below keeps its own layout and historical sequence.

Open [the manuscript](paper/sigbovik/index.html) in Chromium with Times New Roman, Arial and Courier New available. Wait for the SVGs and fonts. Print at 100% using the CSS page size (US Letter), backgrounds on and browser headers and footers off. Keep tagging and document outlines enabled when supported. The screen navigation stays out of the print. The five figure and table labels link to data at the recorded revision.

Inspect all six pages. The title and opening figure share the first page. Section 4, including Table 2, should fit on one page. The final page contains the runnable example and all eleven references. Check the title, collective byline, headings in the PDF outline, embedded fonts, internal citations and HTTPS links. Some Chromium builds duplicate a heading in the outline at a page break. For the checked-in PDF, the outline was matched to the HTML headings and bibliographic metadata added with pypdf, leaving every printed page stream unchanged. The viewer and the Rust checks need no PDF tools.

## Refreshing the figures

Run the following from the repository root. The small Rust program reads five CSVs, checks the arrow counts, shape classifications, shutter intervals and path outcomes, and compares the saved exhibits. To replace the four derived files after reviewing new measurements, pass `--write`.

```sh
lab=$(mktemp -d)
rustc --edition 2021 -D warnings tools/plates.rs -o "$lab/plates"
"$lab/plates"
```

Use the reproduction instructions in [light](light/README.md), [frames](frames/README.md), [origin](origin/README.md), [resonance](resonance/README.md), [continuity](continuity/README.md), [fusion](fusion/README.md), [backaction](backaction/README.md), [afterlight](afterlight/README.md), [recall](recall/README.md), [refrain](refrain/README.md), [undertone](undertone/README.md), [ember](ember/README.md), [kindling](kindling/README.md), [wake](wake/README.md), [vigil](vigil/README.md), [accord](accord/README.md), [vane](vane/README.md), [shoal](shoal/README.md), [foam](foam/README.md), [spindrift](spindrift/README.md) and [fathom](fathom/README.md) to regenerate each room in a scratch directory. Keep the old data until the differences have been accounted for. The paper uses the repository figures [waiting](frames/waiting.svg), [silence](origin/silence.svg), [reunion](paper/reunion.svg), [shutters](afterlight/shutters.svg) and [the delayed chain](recall/chain.svg).

For an updated PDF print [the paper](paper/index.html) in Chromium with A4 paper, 100% scale, backgrounds on, and browser headers and footers off. Wait for the five local images and fonts. For a local print, change relative evidence links in the print DOM to their HTTPS repository URLs under `https://github.com/mila411/aether-architecture/blob/main/docs/`. Keep in-document jumps local. Leave the HTML on disk portable. Check the printed folios (16 pages in edition 04) and confirm that no machine-local links were embedded.

In the [eighth room](afterlight/index.html#phase), check that resetting phase at eight places changes 18 distinct receipts to one. In [the original sea](afterlight/index.html#shared), changing the order must keep the total fixed. Check the anchored links on narrow and wide screens. The room embeds six tables. The remaining seven are available through the [data guide](afterlight/README.md).

In the [ninth room](recall/index.html#chain), switch between flights of 6/48 and 12/48 at four and 4.125 turns per unit. Expect a reversal. Under [faint light](recall/index.html#leak), restore the sensitive eye and check that it starts at 304 before the original yield is crossed at 351. Under [read a past](recall/index.html#read), try a 1% faster clock and compare exact with nearest matching. The [data guide](recall/README.md) includes the terminal equivalents.

In the [tenth room](refrain/index.html#light), compare energy and signed field at contact eight. Flipping alternate signs should exchange the responses. In [successive transfers](refrain/index.html#line), all four rows should give 256 copies at eight transfers. At [thirteen contacts](refrain/index.html#timing), both routes should score 256 before transfer and only the pair should retain that score after 32. At [continuous use](refrain/index.html#live), the 6 + 1 + 6 pair should first miss at 178 or 182 with reversed word order. The [room check](refrain/README.md#reproduce-the-evidence) compares the embedded data with the CSV files.

In the [eleventh room](undertone/index.html), play the three external ports and step to the next change. The [guide](undertone/index.html#guide) separates two histories at delay 12 and transmission 1/4. At full transmission they agree in brightness class. At [fixed error](undertone/index.html#distinguish) the first recipient initially gives 2 distinguishable gaps by Y energy and 24 by balanced detection. Check the embedded records against the [release survey](undertone/README.md#reproduce-the-evidence).

In the [twelfth room](ember/index.html), keep the dial at 102,400. An early cut extinguishes the witness at this time. At [first light](ember/index.html#start), lower the floor from 10⁻⁷ to 10⁻⁹. Check that A appears first. At [the later ticket](ember/index.html#failure) remove the return and check for 64,438 identical late inputs at 71,024. Run the [data and room checks](ember/README.md#reproduce-the-archive).

In the [thirteenth room](kindling/index.html), compare the first material, the relay and the balanced pair. Close both routes at [the shutter](kindling/index.html#balance) and look for an absent episode. In [the counter](kindling/index.html#seams) compare one continuous patch with alternating cells. At [the change of worker](kindling/index.html#crossing), choose case 316. Go to the handoff and step back from key 9 to key 8. The handler changes from process 2 to process 1 as the dial moves backwards. Run the [archive and room checks](kindling/README.md#reproduce-the-archive).

In the [fourteenth room](wake/index.html) inspect contact 13. Exchange signs under [the common port](wake/index.html#port). Choose [history 37](wake/index.html#past) and compare 21 fresh grants with 45. Under [one bit](wake/index.html#order) keep the gap at 16 and change the wait from zero to seven. The early flash moves from 22 to 16. In [the process experiment](wake/index.html#crash) switch from all sent to one more effect. Only the auditor sees the fourth entry. Run the [data and projection checks](wake/README.md#reproduce-the-evidence).

In the [fifteenth room](vigil/index.html) hide the outside paths. The two histories agree through 192 contacts. Change to exit or resumption and inspect contact 59. Under [Duet](vigil/index.html#exchange) open and close the return from B at contact 85. The [reproduction guide](vigil/README.md#reproduce-the-evidence) checks the six projected tables against the archive.

In the [sixteenth room](accord/index.html#eye) add the local pulse at 192. Contact 205 should show different body motions. Switch to the [writer](accord/index.html#write) and compare a half-turn with a half-turn less a hundred millionth of a turn. Check [the silent peer](accord/index.html#failure) at scale 8, period 8 and spacing 1 for 827 additional actions. The six views share an embedded measurement set. [Check the projection](accord/README.md#reproduce-all-25-tables) before publishing.

In the [seventeenth room](vane/index.html#orders) reverse the second pair at gap 8 and check that the common return changes from 36.28% to 88.11%. Mirror both pairs and check that the tilt changes sign while the return stays fixed. The [repeated inquiry](vane/index.html#read) separates two majority destinations at read 52. In [one job](vane/index.html#failure) compare 0 / 4 with 3.575 / 4 at the new delivery. [Verify the embedded measurements](vane/README.md#reproduce-all-17-tables).

In the [eighteenth room](shoal/index.html#sheet) change contact 28 to 29. The three sites at the ends of the plot form one opening across the ring seam. Cut the ring by choosing one origin on a line. In [the late worker](shoal/index.html#job) compare removal at 32 with 34. [Verify the tables and the embedded rows](shoal/README.md#reproduce-all-23-tables).

In the [nineteenth room](foam/index.html#remnants) try Centre only, All except centre and Centre + one. Only the last should pay. In [Two pasts](foam/index.html#histories) add a light leak. At the smallest amplitude the odd difference stays zero as the minimum number of radiating sites goes from 0 to 321. In [After exit](foam/index.html#survivor) switch from Pair · both paid to Pair · stronger, unpaid. The new job remains. [Verify the 15 tables and the embedded measurements](foam/README.md#reproduce-all-15-tables).

In the [twentieth room](spindrift/index.html#flight) select Last return to heat. The third launch disappears. In [Distance](spindrift/index.html#distance) select All eight. The clear sheet records eight collisions at lag five and pays for none. In [Residue](spindrift/index.html#residue) select Candidate recovery. Size nineteen gives 14,310 shapes and 14,309 records. [Verify the 16 tables and the embedded measurements](spindrift/README.md#reproduce-all-16-tables).

In the [twenty-first room](fathom/index.html#motion) stop at the empty line and switch to energy. At [two stations](fathom/index.html#ruler), keep 16 and 8.2. The reader should show seven intervals on one line and a single interval on five. [Drawing all local kinetic energy](fathom/index.html#price) at 2.4 should exclude that distance. [Verify the 28 tables and embedded records](fathom/README.md#reproduce-all-28-tables).

A publication adds only public research material. Keep all credentials, private keys, raw machine logs, developer instructions and disposable broker data outside this tree.
